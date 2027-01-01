# Docrab standard declarations

**Design proposal** · Companion to `SYNTAX.md` · 13 declarations

A topic can be ordinary Markdown. Add a declaration when the builder needs to do something specific, such as reuse a passage, select content for a book or identify a testable requirement. This proposal keeps the v0.1.0 build separate from later language features.

## Read the syntax

- `{{ product.name }}` reads a book value as plain text. This inline form belongs to the language and is separate from the 13 declarations.
- `{% include "guide.md" %}` stands alone. All other declarations have a matching closing tag, such as `{% warning %}` and `{% endwarning %}`.
- Write block tags on their own lines. Leave blank lines around them for readability in Markdown viewers. At the top level, start at the left margin.
- Use double-quoted literal arguments. Attributes are named, unique and order-independent. Titles must contain visible text. The only positional argument is the target of `include`.
- Never interpret declarations in inline code, indented code blocks or fenced blocks, including Mermaid diagrams. Book values are escaped as text and never parsed again. The dialect has no loops, assignments, filters, calls or arbitrary expressions.

Use lowercase declaration names. A book key is a name such as `edition` or a dotted path such as `product.name`. Each segment starts with an ASCII letter and continues with letters, digits or underscores.

## Catalog

A **flow** body accepts Markdown and flow declarations. Flow declarations work at the topic level and in other flow bodies. A **topic-only** declaration must appear outside all other declarations in its source file. Each container needs content.

| Declaration | Arguments | Where and how it works |
| --- | --- | --- |
| `include` | One quoted target | Flow. Insert a file, section or named fragment here. |
| `snippet` | Required `id` | Topic-only. Name a visible flow body for reuse. |
| `when` | One or more book attributes | Flow. Retain the body when all attributes match. |
| `note` | Optional `title` | Flow. Explain context needed to understand the topic. |
| `tip` | Optional `title` | Flow. Offer a useful shortcut or alternative. |
| `warning` | Optional `title` | Flow. Explain a risk and how to avoid it. |
| `danger` | Optional `title` | Flow. Flag a serious or irreversible consequence. |
| `tabs` | Optional `title` | Flow. Group one or more `tab` blocks with distinct titles. |
| `tab` | Required `title` | Direct child of `tabs` only. Contains flow. |
| `details` | Required `title` | Flow. Show the title as a disclosure control for optional content. |
| `requirement` | Required `title` | Topic-only. Group a requirement key, statement, constraints and acceptance criteria. |
| `constraint` | None | Direct child of `requirement`. One invariant expressed in Markdown. |
| `acceptance` | None | Direct child of `requirement`. One observable check expressed in Markdown. |

## Reuse a passage without losing its source

In `guides/preflight.md`, the marked passage remains visible to someone reading the original topic.

```markdown
{% snippet id="checks" %}

{% note title="Check the previous release" %}

Read the [recovery steps](recovery.md) before publishing.

{% endnote %}

{% endsnippet %}
```

In `index.md`, insert the passage with one line.

```markdown
{% include "guides/preflight.md#checks" %}
```

The generated link in `index.html` points to `guides/recovery.html`. The same link in `guides/preflight.html` points to `recovery.html`. Resolve links and nested includes from the original source file, then compute the browser URL from the destination page. Keep the source span and inclusion chain for diagnostics.

| Target | Inserted content |
| --- | --- |
| `"topic.md"` | The topic body, omitting topic metadata and the first H1 title. |
| `"topic.md#install"` | The body of a matching heading up to the next heading of equal or higher rank. Omit the selected heading itself. |
| `"topic.md#checks"` | The body of a named snippet, omitting its wrapper and ID. |

Keep paths relative to the declaring file and inside the documentation root. Resolve them through the source index. Snippet IDs and heading anchors must be unambiguous in their topic. Reject circular expansion with the chain of selected targets. Reusing the same snippet in separate branches is valid. Ordinary links can form cycles.

## Select content for a book

```markdown
{% when edition="enterprise" platform="linux" %}

{% warning title="Shared runner" %}

Publish only from the protected release job.

{% endwarning %}

{% endwhen %}
```

Compare each key with a book value using exact, case-sensitive string equality. Check every key on a reached `when`. A missing key is an error. A known value that differs omits the body.

Parse and check declaration names, argument shapes and nesting in every branch. Resolve data, includes and links only in active content. A typo in a closing tag always fails. An unavailable file used solely by another edition does not block this book.

## Present choices and supporting material

```markdown
{% tabs title="Publication method" %}

{% tab title="Local" %}

Open `site/index.html` in a browser.

{% endtab %}

{% tab title="CI" %}

{% tip %}

Archive the generated site after a successful build.

{% endtip %}

{% endtab %}

{% endtabs %}

{% details title="How to verify the result" %}

Open the start page offline and follow a link in both directions.

{% enddetails %}
```

Only `tab` children and whitespace are allowed directly inside `tabs`. Render labelled sections in source order so that every panel remains readable offline without scripts. An enhanced tab control starts on the first panel, supports arrow-key navigation and exposes its selected state. Opening a fragment reveals the target panel or collapsed section. A callout always has a visible label conveying its kind, even without color. Use the W3C [tabs](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/) and [disclosure](https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/) patterns when checking keyboard behavior.

## Write a requirement that can be cited

The example topic uses the proposed optional topic ID. A normal Markdown heading supplies the local requirement key, so a plain viewer can create the same anchor.

```markdown
<!-- docrab:id=build-validation -->

# Build validation

{% requirement title="Preserve the previous site" %}

## REQ-001

A missing Markdown page must stop the build before publication.

{% constraint %}

Every file in the existing site must remain unchanged.

{% endconstraint %}

{% acceptance %}

Rename a linked page and rebuild. The command exits with a nonzero status and reports the referring file and missing destination.

{% endacceptance %}

{% endrequirement %}
```

Start the body with one H2 containing only the key. Follow it with a nonempty statement, zero or more constraints, then one or more acceptance criteria. Each child contains ordinary Markdown without nested declarations. The heading owns the anchor. Do not emit a second anchor on the wrapper.

Keys and snippet IDs begin with an ASCII letter and continue with ASCII letters, digits, hyphens or underscores. Normalize to lowercase for lookup. Reject duplicate anchors in the rendered page, including those introduced by reuse.

- **Markdown link** — `[REQ-001](specs/build.md#req-001)`.
- **Task citation** — `build-validation#req-001`. Fall back to the topic path when it has no explicit ID.
- **Traceability** — keep the original topic, key, title, statement, constraints, ordered checks and source spans. An included copy keeps the original identity. Pin a Git revision when the exact wording matters.

Numbering and acceptance criteria apply only to explicit requirement blocks. Ordinary Markdown sections remain valid without them.

## Validation contract

| Problem | Diagnostic | What the author needs |
| --- | --- | --- |
| Unknown tag or argument | `unknown-declaration` or `invalid-arguments` | The offending token and the supported form. |
| Missing or incorrect closing tag | `unexpected-end` | Both opening and closing locations, plus the expected tag. |
| Misplaced child or invalid body | `invalid-parent` or `invalid-body` | The enclosing block and the required shape. |
| Missing data in an active branch | `missing-value` | The key and the book being built. |
| Missing or disallowed include | `missing-target` or `outside-root` | The original path, source and inclusion chain. |
| Recursive inclusion | `include-cycle` | The sequence of selected targets that closes the cycle. |
| Colliding names or anchors | `duplicate-id` | The normalized ID and both source locations. |

Report errors before publishing any HTML. Keep source locations even when a value or passage came from another file. In Rust, keep the declaration catalog separate from the document tree. Parse named tags into typed nodes, select active content, resolve includes, then validate the resulting page anchors and links before publishing the build plan.

## Suggested delivery order

1. **Parser and callouts.** Test named closing tags, code boundaries and the four labelled callouts.
2. **Content reuse.** Add values, `when`, `snippet` and `include` to the roadmap’s reuse milestone. Verify nested relative paths and diagnostics first.
3. **Requirements.** Test citations and extraction against a small specification.
4. **Layout.** Add `details` and accessible tabs with a readable static fallback.

A second insertion keyword would duplicate `include`. Use Markdown links for references. Revisit `unless`, glossary lookup and columns when a working manual demonstrates what the current set cannot express. Keep diagrams in ordinary language-tagged fences.
