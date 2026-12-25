//! One `join`: `PROTOCOL.md` §4.1's checks, in its order, and the backfill a seated join is owed.
//!
//! Nothing here touches the socket; the handshake in `session.rs` sends what this decides. Before the
//! welcome, a join owed a backfill only opens its history (or probes where a read failed) — work that
//! does not grow with the history; the backfill itself is read after the welcome (pr-ca13 §3.1).

use tokio::time::Instant;

use super::Connection;
use super::backfill::Streaming;
use crate::admission::{Credential, Nickname, OfferedInvite, OfferedResume, UNAUTHORIZED_DELAY};
use crate::host::Seated;
use crate::protocol::{ClosingReason, PROTOCOL_VERSION, PerceivedJoin, Refusal, RefusalCode};
use crate::seats::{Departure, JoinRequest};

/// What one `join` came to.
pub(super) enum Joining {
    /// The connection has its seat, the credential that admitted it, and the `perceived` backfill it
    /// is owed, already being read.
    Seated(Box<Seated>, Nickname, Credential, Option<Streaming>),
    /// Refused; the connection stays in the handshake and may join again.
    Refused(Refusal),
    /// Refused, and the connection ends: a mismatched protocol, or a wrong invite.
    Closed(Refusal, ClosingReason),
}

/// A join's credentials and options, before any of them is trusted.
pub(super) struct Offered {
    pub(super) protocol: u32,
    pub(super) invite: OfferedInvite,
    pub(super) nickname: String,
    pub(super) resume: Option<OfferedResume>,
    pub(super) take_over: bool,
    pub(super) perceived: Option<PerceivedJoin>,
}

/// `PROTOCOL.md` §4.1's checks, in its order. The first that fails decides the answer.
pub(super) async fn join(
    connection: &Connection,
    offered: Offered,
    seat: mineworld_contracts::EntityKey,
    arrived: Instant,
) -> Joining {
    if offered.protocol != PROTOCOL_VERSION {
        return Joining::Closed(
            Refusal::new(RefusalCode::ProtocolMismatch).detail(format!(
                "this server speaks protocol {PROTOCOL_VERSION}, and the join speaks {}",
                offered.protocol
            )),
            ClosingReason::ProtocolMismatch,
        );
    }
    let Ok(credential) = connection.admission.admit(&offered.invite) else {
        // Measured from the frame's arrival, so the answer's timing says nothing about the check.
        tokio::time::sleep_until(arrived + UNAUTHORIZED_DELAY).await;
        return Joining::Closed(
            Refusal::new(RefusalCode::Unauthorized).detail("that is not this server's invite"),
            ClosingReason::Unauthorized,
        );
    };
    let nickname = match Nickname::new(&offered.nickname) {
        Ok(nickname) => nickname,
        Err(error) => {
            return Joining::Refused(Refusal::new(RefusalCode::InvalidNickname).detailed(error));
        }
    };
    // The seat and who may have it are the world thread's to decide (`PROTOCOL.md` §4.2): the
    // resume, the takeover flag and the credential's rights travel with the seat — seat names and a
    // boolean, never the token (`ARC-40`, step-12 I-5) — and nothing here holds a binding.
    let request = JoinRequest {
        seat,
        take_over: offered.take_over,
        resume: offered.resume,
        session: connection.session,
        rights: credential.rights.clone(),
    };
    let seated = match connection
        .host
        .join_perceiving(request, offered.perceived)
        .await
    {
        Ok(seated) => seated,
        Err(refusal) => return Joining::Refused(refusal),
    };
    // A history that cannot be opened now — or that failed for an earlier connection and still fails
    // where it did — is answered `cursor_unavailable` with nothing granted, and the connection may
    // join again. The read itself starts now and is sent after the welcome.
    let Some(backfill) = seated.perceived().and_then(|start| start.backfill.clone()) else {
        return Joining::Seated(Box::new(seated), nickname, credential, None);
    };
    let backfills = connection.host.backfills();
    match backfills.open(&backfill.history).await {
        Ok(()) => {
            let streaming = backfills.start(&backfill, seated.observer());
            Joining::Seated(Box::new(seated), nickname, credential, Some(streaming))
        }
        Err(refusal) => {
            connection.host.leave(seated, Departure::Left);
            Joining::Refused(refusal)
        }
    }
}
