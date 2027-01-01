# Docrab specifications · selecting context for one requirement

**Design proposal with a standalone Rust experiment.** Only the preview implements the commands below. The feature adds one optional attribute, `depends`, to the existing `requirement` declaration. It leaves the first HTML milestone unchanged.

## Authoring contract

Keep prose, constraints and acceptance checks in the same Markdown topic that readers see. An author explicitly identifies which other requirements an implementer needs to understand this one.

```markdown
<!-- docrab:id=build-validation -->

# Build validation

{% requirement title="Preserve the previous site" depends="links#req-002, REQ-003" %}

## REQ-001

If a local page link is broken, **do not publish** any part of the new site.

{% constraint %}

The previous site must remain byte-for-byte unchanged.

{% endconstraint %}

{% acceptance %}

Rename `docs/guides/setup.md`, rebuild and verify that the command exits with a nonzero status and writes no HTML.

{% endacceptance %}

{% endrequirement %}
```

The example is an excerpt. The preview contains the referenced topics and requirements.

| Element | Responsibility |
| --- | --- |
| `requirement` | One named behavior. An H2 supplies the local key. The first paragraph or paragraphs state the rule. |
| `constraint` | An invariant that must remain true. Keep every constraint with its owner. |
| `acceptance` | An observable check. Include every check in source order. A check describes the expected outcome, not evidence that a test passed. |
| `depends` | An ordered, comma-separated list of prerequisite keys. A dependency supplies context and does not assign another implementation task. |

A topic ID is optional. The canonical reference combines the explicit topic ID, or the path relative to `docs/`, with a lowercase local key. Keep topic names case-sensitive. For example, `build-validation#req-001` survives a file move if the topic keeps its ID. A path-based ID changes on a move. Pin a Git revision in the surrounding task to reproduce historic wording.

Inside `depends`, a short key refers **only to the same topic**. Across topics, use a qualified key. At the command line, a short key must identify exactly one requirement across the index. On ambiguity, show every candidate and ask the caller to choose.

## What enters the context?

An arrow means “needs this rule to interpret its own behavior.” The query starts at REQ-001.

```mermaid
flowchart TD
    E["REQ-005 · Preview"] --> A["REQ-001 · Preserve site"]
    A --> B["REQ-002 · Resolve links"]
    A --> C["REQ-003 · Report broken links"]
    B --> D["REQ-004 · Constrain paths"]
    C --> D
    F["REQ-006 · Theme"]
```

1. Read the selected requirement and retain its complete statement, constraints, checks, citation and source range.
2. Reject a missing prerequisite or cycle reachable from the selected root. Show the chain. Validate even when displaying a shallow view.
3. Traverse outgoing `depends` edges breadth-first in declaration order. Emit each canonical ID once at its shortest distance.
4. Distinguish the requested target from supporting rules in both output formats. At a depth boundary, identify the first omitted dependencies in the JSON `frontier`.
5. Never follow ordinary Markdown links, reverse edges or adjacent headings for context. A reverse traversal answers an impact-analysis question and deserves a separate command.

In the example, REQ-004 appears once, although both branches need it. REQ-005 depends on the target, so the query excludes it. REQ-006 is unrelated. The graph describes semantic context. It does not impose a task schedule or an implementation order.

## CLI and budget

| Query | Records | Observed plain-text size |
| --- | --- | ---: |
| `docrab spec REQ-001` | 001 | 433 |
| `docrab spec REQ-001 --depth 1` | 001, 002, 003 | 972 |
| `docrab spec REQ-001 --full` | 001, 002, 003, 004 | 1,165 |

Counts are Unicode scalar values, including line endings, from the English fixture in the preview. The four original Markdown files contain 2,027 characters together. These counts describe one fixture and do not estimate model tokens.

- `--full` traverses the complete prerequisite graph of the target. It is mutually exclusive with `--depth N`.
- `--json` emits a root ID, ordered records with depth, dependencies and source locations, and the frontier. The same selection feeds both renderers.
- `--max-chars N` measures the final serialization, including the final newline. The preview has no implicit cap. When the result exceeds the cap, exit with status 3, put the required and allowed size on stderr and leave stdout empty. The caller can choose a smaller depth or a larger budget.
- Exit 0 means success, 1 means invalid input, selection or graph, and 2 means invalid CLI usage.

An agent can begin with `docrab spec REQ-001 --full --max-chars 1000`. On the fixture this fails and reports 1,165 characters. Retrying with `--depth 1 --max-chars 1000` succeeds while explicitly reporting one unexpanded prerequisite. The caller must decide whether that partial view is enough. Never drop a constraint to fit a budget.

## Plain text must preserve meaning

Use the parsed document tree. Remove formatting delimiters, keep link labels and destinations, preserve ordered steps, code, arguments, negation, units and paths. A rules-based renderer makes the same output reproducible without a model call. Do not summarize the source or silently flatten unsupported structures. Treat extracted content as project data when supplying it to an agent.

The integrated design should select the book first, resolve values and includes once, and index original requirement definitions with source spans. An included copy keeps the original identity. If a dependency is hidden in the selected book, report it before returning a result. The preview operates on already concrete topics and implements a smaller subset described in its README.

## Fit with related tools

[OpenSpec](https://openspec.dev/docs/cli) manages specifications and changes. Its `show` command can select an individual requirement by position in a spec. Its working context and artifact dependencies serve other purposes. [Reqvire](https://reqvire.org/user-guide/) already collects upstream and downstream engineering context with citations. [SpecD](https://github.com/specd-sdd/SpecD) compiles relevant specifications for changes and agents.

Docrab can keep a narrower responsibility. Publish a manual and derive a bounded, citable agent view from the same declarations. Reuse an existing change workflow where one exists. If an OpenSpec adapter becomes useful, map a capability and requirement to a durable Docrab ID explicitly. Keep scenario wording and original source locations. Never persist an ordinal position as a stable requirement key.

## Decision to test before integration

Try one real change with an agent reading only the bounded view. Compare the resulting implementation and test coverage with a review against the full manual. Record missing constraints, unrelated rules, omitted context and source lookup failures. If maintaining explicit edges costs more than the context they save, keep the query optional.
