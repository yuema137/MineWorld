# AGENTS.md: start here if you are a coding agent

MineWorld is an open-source framework for building persistent, living worlds out of installable packs. The
simulation decides what is true, controllers (a human, rules, a language model, an outside agent) only propose
actions, and the 2D and 3D clients only show the result.

- **To build a world from a description:** follow [`docs/onboarding/ONBOARDING.md`](docs/onboarding/ONBOARDING.md).
  You do not need to change the framework.
- **To play in a world:** see [`clients/agent`](clients/agent/README.md).
- **To change the framework or write a pack:** read [`CLAUDE.md`](CLAUDE.md) in full first. Despite its name, it is the
  guide for every coding agent, whatever its provider: where things live, how to build and check, how a change
  is agreed and reviewed, and the engineering rules that bind it.

This file does not add rules of its own.
