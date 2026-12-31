# Synthetic Runtime qualification inputs

These 17 retained inputs were created by the public test constructor at
`dbe98441fc:adl/tools/test_validate_v0922_runtime_qualification.py`.
They contain invented local metadata, tiny JSON/log archives and fixture review
records. They are not actual owner evidence, provider execution, installation
acceptance or release authority. `files.json` maps the flat inputs into an isolated
Rust test directory and pins their bytes. `pins.json` is a synthetic test-only
expected inventory; the CLI always uses its compiled production pins.
