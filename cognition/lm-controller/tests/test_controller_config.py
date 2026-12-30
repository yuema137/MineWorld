"""The LM controller's configuration: refusals by name, and precedence (pr-s10-p6 §5.13, C3).

A refusal names the key or the file and never repeats a value from the file (I-16). Precedence is most
specific first: a seat's override, then its backend's, then `[retry]`, then the bundled default.
"""

from __future__ import annotations

from pathlib import Path

import pytest
from pydantic import ValidationError

from mineworld_cognition.config import (
    BUNDLED_RETRY,
    CognitionConfig,
    ConfigError,
    controller_for,
    default_acts_after_words,
    layer_policy,
    load,
)

BASE = '[recording]\nmode = "scripted"\n'
PLANTED = "sk-test-PLANTED-value"


def write(directory: Path, text: str) -> Path:
    path = directory / "cognition.toml"
    path.write_text(text, encoding="utf-8")
    return path


@pytest.mark.parametrize(
    ("extra", "names"),
    [
        ("bogus = 1\n", "bogus"),
        ("[controller]\nconsult_deadline_s = 121\n", "controller.consult_deadline_s"),
        ("[controller]\nmax_calls = 0\n", "controller.max_calls"),
        ("[controller]\nrecall_episodes = 9\n", "controller.recall_episodes"),
        ("[controller]\nheld_act_minutes = 0\n", "controller.held_act_minutes"),
        ("[controller]\nheld_act_minutes = 121\n", "controller.held_act_minutes"),
        (
            '[controller]\nacts_after_words = ["moor", "Not A Kind"]\n',
            "controller.acts_after_words.1",
        ),
        ('[controller]\nacts_after_words = ["moor", ""]\n', "controller.acts_after_words.1"),
        ('[controller]\nacts_after_words = ["moor", "moor"]\n', "named more than once: moor"),
        (
            '[seat_overrides.alice.controller]\nacts_after_words = ["moor", "moor"]\n',
            "seat_overrides.alice.controller.acts_after_words",
        ),
        ('invite_env = "abc-123"\n', "invite_env"),
        ('nickname = ""\n', "nickname"),
        ('[retry.transport]\npolicy = "Bad Id"\n', "retry.transport.policy"),
        (
            "[seat_overrides.alice.controller]\nmax_calls = 99\n",
            "seat_overrides.alice.controller.max_calls",
        ),
    ],
)
def test_out_of_bounds_and_unknown_keys_are_refused_by_name(
    tmp_path: Path, extra: str, names: str
) -> None:
    path = write(tmp_path, extra + BASE)
    with pytest.raises(ConfigError) as refused:
        load(path)
    message = str(refused.value)
    assert names in message
    assert "abc-123" not in message
    assert "Bad Id" not in message


def test_a_pasted_invite_value_is_never_echoed(tmp_path: Path) -> None:
    path = write(tmp_path, f'invite_env = "{PLANTED}"\n' + BASE)
    with pytest.raises(ConfigError) as refused:
        load(path)
    assert PLANTED not in str(refused.value)
    assert "invite_env" in str(refused.value)


def test_a_store_inside_a_world_directory_is_refused(tmp_path: Path) -> None:
    world = tmp_path / "world"
    world.mkdir()
    (world / "world.yaml").write_text("id: x\n", encoding="utf-8")
    path = write(tmp_path, 'store = "world/state"\n' + BASE)
    with pytest.raises(ConfigError, match="store directory"):
        load(path)


def test_relative_store_and_decisions_are_resolved_against_the_file(tmp_path: Path) -> None:
    path = write(tmp_path, 'store = "state"\ndecisions_json = "seats.json"\n' + BASE)
    config = load(path)
    assert config.store == str(tmp_path.resolve() / "state")
    assert config.decisions_json == str(tmp_path.resolve() / "seats.json")


def test_a_configuration_without_the_new_keys_still_loads(tmp_path: Path) -> None:
    config = load(write(tmp_path, BASE))
    assert config.invite_env == "MINEWORLD_INVITE"
    assert config.controller.consult_deadline_s == 20
    assert config.seats is None


def _config(data: dict[str, object]) -> CognitionConfig:
    return CognitionConfig.model_validate({"recording": {"mode": "scripted"}, **data})


LAYER_POLICY_CASES: list[tuple[str, dict[str, object], str, str | None, str, str | None]] = [
    # (description, config data, seat, backend, expected policy id, expected first parameter)
    ("bundled default", {}, "alice", None, "fixed", "attempts"),
    (
        "global beats bundled",
        {"retry": {"content": {"policy": "none"}}},
        "alice",
        None,
        "none",
        None,
    ),
    (
        "backend beats global",
        {
            "retry": {"content": {"policy": "none"}},
            "backends": {
                "local": {
                    "base_url": "http://127.0.0.1:1/v1",
                    "model": "m",
                    "retry": {"content": {"policy": "fixed", "parameters": {"attempts": 9}}},
                }
            },
        },
        "alice",
        "local",
        "fixed",
        "attempts",
    ),
    (
        "seat beats backend and global",
        {
            "retry": {"content": {"policy": "none"}},
            "backends": {
                "local": {
                    "base_url": "http://127.0.0.1:1/v1",
                    "model": "m",
                    "retry": {"content": {"policy": "fixed", "parameters": {"attempts": 9}}},
                }
            },
            "seat_overrides": {
                "alice": {"retry": {"content": {"policy": "fixed", "parameters": {"attempts": 2}}}}
            },
        },
        "alice",
        "local",
        "fixed",
        "attempts",
    ),
]


@pytest.mark.parametrize(
    ("description", "data", "seat", "backend", "policy", "parameter"),
    LAYER_POLICY_CASES,
    ids=[case[0] for case in LAYER_POLICY_CASES],
)
def test_layer_precedence_is_seat_then_backend_then_global_then_bundled(
    description: str,
    data: dict[str, object],
    seat: str,
    backend: str | None,
    policy: str,
    parameter: str | None,
) -> None:
    chosen = layer_policy(_config(data), seat, backend, "content")
    assert chosen.policy == policy
    if parameter is not None:
        assert parameter in chosen.parameters
    if description == "bundled default":
        assert chosen == BUNDLED_RETRY["content"]


def test_a_seat_override_changes_only_its_own_bounds() -> None:
    config = _config(
        {
            "controller": {"recall_episodes": 8},
            "seat_overrides": {"alice": {"controller": {"recall_episodes": 6}}},
        }
    )
    assert controller_for(config, "alice").recall_episodes == 6
    assert controller_for(config, "bob").recall_episodes == 8
    assert controller_for(config, "alice").max_calls == 5


def test_the_social_backend_sets_the_reply_deadline_between_the_seat_and_the_controller() -> None:
    """B2 (operator ruling 2026-12-07): a reply deadline per backend, a local model 40 s, a hosted one 20 s."""
    local = {"base_url": "http://127.0.0.1:11434/v1", "model": "m", "consult_deadline_s": 40}
    config = _config(
        {
            "tiers": {"social": "local"},
            "backends": {"local": local, "hosted": {"preset": "openai", "model": "m"}},
            "controller": {"consult_deadline_s": 20},
            "seat_overrides": {"bob": {"controller": {"consult_deadline_s": 30}}},
        }
    )
    assert controller_for(config, "alice").consult_deadline_s == 40, (
        "the backend beats [controller]"
    )
    assert controller_for(config, "bob").consult_deadline_s == 30, "the seat beats the backend"
    hosted = _config(
        {
            "tiers": {"social": "hosted"},
            "backends": {"local": local, "hosted": {"preset": "openai", "model": "m"}},
            "controller": {"consult_deadline_s": 20},
        }
    )
    assert controller_for(hosted, "alice").consult_deadline_s == 20, (
        "only the social backend's counts"
    )


def test_a_seat_reads_attributes_in_its_own_locale_typed_either_way() -> None:
    # M-k-7: the seat override's locale wins for that seat only; `zh-Hans` is normalised (S30-k §5.9).
    config = _config(
        {
            "controller": {"locale": "fr"},
            "seat_overrides": {"alice": {"controller": {"locale": "zh-Hans"}}},
        }
    )
    assert controller_for(config, "alice").locale == "zh_Hans"
    assert controller_for(config, "bob").locale == "fr"
    assert controller_for(_config({}), "bob").locale == "en"


def test_a_malformed_locale_is_refused_by_key() -> None:
    with pytest.raises(ValidationError, match="locale"):
        _config({"controller": {"locale": "Chinese"}})


def test_the_kinds_of_act_come_from_the_file_and_a_given_list_replaces_them(tmp_path: Path) -> None:
    """`controller/defaults.toml` is in the package. What an operator names stands in place of all of it."""
    plain = load(write(tmp_path, BASE))
    default = controller_for(plain, "alice")
    assert tuple(default.acts_after_words) == default_acts_after_words() != ()
    assert default.held_act_minutes == 10
    text = '[controller]\nacts_after_words = ["moor"]\nheld_act_minutes = 45\n'
    text += "[seat_overrides.bob.controller]\nacts_after_words = []\n"
    given = load(write(tmp_path, text + BASE))
    alice, bob = controller_for(given, "alice"), controller_for(given, "bob")
    assert (alice.acts_after_words, alice.held_act_minutes) == (["moor"], 45)
    assert (bob.acts_after_words, bob.held_act_minutes) == ([], 45)
