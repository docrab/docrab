# Declaration contract fixtures

These files describe intended behavior for a future implementation. The generator and a test runner are outside this design bundle. See [the proposal](../../STANDARD_LIBRARY.md) for the authoring rules.

## What to inspect

- [Catalog](catalog.json) lists 13 declaration signatures. Each entry defines its parent context, body shape, arguments and closing tag. Book values are a separate inline form.
- [Example manual](docs/index.md) exercises the catalog across four topics. [Preflight](docs/guides/preflight.md) owns a shared passage with a relative link. [Build validation](docs/specs/build.md#req-001) contains a requirement with two independent checks.
- [Expected requirement](requirement.expected.json) shows one proposed record for tools that consume the original requirement. Line numbers are one-based and inclusive. Each text line points to the first line of content. The recorded path is relative to this fixture directory.
- [Cases](cases.json) contains 9 successful builds or expansions and 18 expected failures.

## Using the cases in a Rust test

Start each case with a fresh project. Overlay its flat `book` map onto `defaults`. A directory case reads all files below `directory` relative to this folder. A `sources` case uses only its in-memory map. These fragments exercise declarations without requiring a full project or CLI.

For a successful case, collect visible text from the entry page and keep code examples literal. Check every supplied expectation.

| Field | Observation |
| --- | --- |
| `heading` | Text of the first H1 after value substitution. |
| `warning_visible` | Whether the shared runner warning appears in the entry page. |
| `hrefs` | Authored link destinations on the entry page, in document order, after rewriting. |
| `excluded` | Text absent from the entry page. |
| `occurrences` | Exact substring counts in the expanded entry text. |
| `literal_count` | Total unexpanded markers in inline, indented and fenced code in the example. |
| `criteria`, `citation` | Number of acceptance blocks and citation of the requirement in the manual. Compare the full extracted record with the expected JSON. |

For a failure, check the primary diagnostic, confirm that no HTML is published and verify that a previously generated site is unchanged. For example, `invalid-inactive-branch` exercises structural validation while `inactive-path` exercises lazy resolution.

Markdown viewers show the source tags. Only a Docrab implementation of the proposal would expand them.
