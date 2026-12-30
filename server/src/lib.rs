//! The MineWorld world server: one authoritative world, and the clients connected to it.
//!
//! ```text
//! HTTP        /health, /status            control and status
//! HTTP        /admin/…                    the host's surface, behind a bearer token (ARC-44)
//! WebSocket   /ws                         per-observer observations out, ActionRequests in
//! ```
//!
//! `docs/NETWORKING.md` is the specification this crate implements, and `server/PROTOCOL.md` is the
//! frame-level contract a client is written against. Four of this crate's properties are not
//! negotiable, and each is placed where it cannot be forgotten:
//!
//! ```text
//! INV-13   one perception call per connected observer, and no frame that widens a scope
//!          — see runtime::WorldRuntime::sweep and protocol::ClientFrame
//! INV-6    the server allocates every ActionId and every instant; a client has neither
//!          — see runtime::ActionIds and host::WorldHost::submit
//! §2       a client may act, and may never assert. A frame that states a fact is a protocol
//!          violation — see protocol::ClientFrame::decode and RefusalCode::UnknownFrame
//! §1       one binary for localhost and network alike; there is no single-player path here
//!          — see app::serve
//! ```
//!
//! # The shape of it
//!
//! ```text
//! admission   who may join: the invite, the offered invite, the nickname, the admin token
//! app         the router: /health, /status, /ws, and /admin when an admin token is given
//! admin       the admin surface: sessions, seats, kick, release, pause and resume (ARC-44)
//! parity      AC-13's comparison: what it means for two clients to ask the same thing
//! session     one client's conversation: join, then observations out and requests in
//! host        WorldHost — the handle, the seats, and the thread a World must live on
//! seats       who drives each seat: free, hosted, connected or held — and its only writer
//! hosted      the seam an in-server controller is written to; the server names none
//! runtime     the world thread: the clock, the request allocator, the subscribers, the consults
//! perception  the one seam a hosted world provides: what each observer perceives
//! protocol    the frames, and nothing else a client may say
//! ```
//!
//! The kernel never sees an HTTP or WebSocket type, and nothing in this crate decides a world rule:
//! admissibility is the kernel's and the systems', and perception is a perception system's
//! (`INV-14`, `ENGINEERING_RULES.md` §8).
//!
//! # Hosting a world
//!
//! ```no_run
//! use mineworld_server::{Admission, HostConfig, HostedWorld, InviteToken, SeatRoster, WorldHost, app};
//! use mineworld_kernel::World;
//! use mineworld_contracts::EntityKey;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! // The world is built inside its own thread, because a World is not Send.
//! let host = WorldHost::spawn(HostConfig::default(), || {
//!     let mut world = World::new();
//!     // world.install(...) every System Pack this world is composed of, then:
//!     Ok(HostedWorld::new(world).seating(SeatRoster::empty()))
//! })
//! .await?;
//!
//! // Every client presents this invite in its join (PROTOCOL.md §4.1); there is no open mode.
//! let invite = InviteToken::generate()?;
//! let (listener, address) = app::bind("127.0.0.1:7878".parse()?).await?;
//! println!("listening on ws://{address}/ws");
//! app::serve(listener, host, Admission::new(invite)).await?;
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod admin;
pub mod admission;
pub mod app;
pub mod host;
pub mod hosted;
pub mod parity;
pub mod perception;
pub mod protocol;
mod runtime;
pub mod seats;
mod session;
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub mod test_hooks;

pub use admission::{
    AdminToken, Admission, AdmissionError, Credential, CredentialKind, GrantToken, InviteToken,
    Nickname, OfferedInvite, OfferedResume, ResumeSecret, SeatGrant, SeatRights,
    UNAUTHORIZED_DELAY, Unauthorized,
};
pub use app::Access;
pub use host::{
    Backfill, HostConfig, HostError, HostedWorld, Observations, Perceived, PerceivedStart,
    RequestBudget, SeatRoster, Seated, Streamed, Streams, Submitted, SubscriptionId,
    TimeScaleChoice, WireFact, WorldHost,
};
pub use hosted::{HostedAnswer, HostedController, HostedFactory, NEVER, NextChange};
pub use mineworld_persistence::WorldRevision;
pub use parity::{RequestField, SemanticCore, differing_fields, semantic_core};
pub use perception::{
    EventPerception, HistoryUnavailable, PerceivedHistory, PerceivesNoEvents, PerceivesNothing,
    Perception, PerceptionContext, ReadEnd, RefusedRequest,
};
pub use protocol::{
    ClientFrame, ClockState, ClosingReason, CorrelationToken, FactReader, PROTOCOL_VERSION,
    PayloadForm, PerceivedJoin, ProtocolError, Refusal, RefusalCode, ServerFrame, SessionId,
    SystemSummary, TookOver, WireObservation, WirePayload, WorldInstanceId, WorldSummary,
    wire_fact,
};
pub use seats::{Departure, JoinRequest, SeatReport, SeatState};
