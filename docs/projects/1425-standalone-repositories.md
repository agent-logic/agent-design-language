# Standalone DDHT and Cognitive Keyboard repositories

Setup owner: Agent Logic. Source issue: [#1425](https://github.com/agent-logic/agent-design-language/issues/1425).

Both projects have independent private repositories under the Agent Logic organization. The authenticated operator has push access; the organization default repository permission is read for organization members. No individual account access or credential material was added by this setup.

| Project | Canonical repository | Verified main commit | Build / validation |
| --- | --- | --- | --- |
| DDHT | [agent-logic/ddht](https://github.com/agent-logic/ddht) | `ef5e1e189755e68e39dc942caa2ccb490b35ebf9` | Rust workspace and locked dependency build; `bash run-demo.sh`; [CI 46495884160](https://github.com/agent-logic/ddht/actions/runs/46495884160), macOS 15 and Ubuntu 24.04 jobs succeeded. |
| Cognitive Keyboard | [agent-logic/cognitive-keyboard](https://github.com/agent-logic/cognitive-keyboard) | `2b8da8ac2a65563f3cc9dde400ed277a5e67cd93` | `./build-and-test.sh`; [CI 51641962992](https://github.com/agent-logic/cognitive-keyboard/actions/runs/51641962992), macOS fixture/build succeeded. |

DDHT was already imported and delivered through its own issue 1 / PR 2. This setup verifies that delivery rather than duplicating the source or changing its experimental operating contract. The standalone README documents Rust 1.92, Python, trusted loopback operation, build/test commands and limitations.

Cognitive Keyboard imports six reviewed source/build files from the recovered Techne prototype. Its `IMPORT_MANIFEST.json` records each original SHA-256. The only source deviation corrects the printed check count from 8 to 9; every original assertion is retained. Its README names Agent Logic as owner, macOS 14+ requirements, build command, optional local Ollama dependency and experimental editor scope. A fresh local Git checkout also passed all 22 suggestion fixtures and 9 editor/model-output checks and compiled the SwiftUI executable.

The keyboard import excludes compiled executables/app bundles, screenshots/reference assets, raw agent traces, model benchmark/proof outputs, caches and credentials. Its fixture tests use synthetic model output and make no model calls. The original prototype remains untouched.

These are source/repository qualification results, not production acceptance. Keyboard UI interaction, model quality and system-wide keyboard support are not established by compilation/fixtures. DDHT retains its documented trusted-loopback and manual-recovery limits. No Runtime code was migrated, public release made or cloud service deployed.
