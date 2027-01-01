# Docrab Markdown syntax

**Design draft.** Docrab uses Jinja-style delimiters and named closing tags. The examples describe proposed behavior for the generator. Ordinary Markdown remains a complete way to write a topic.

## Three forms

| Form | Example | Meaning |
| --- | --- | --- |
| Inline value | `{{ product.name }}` | Read a value from the book’s data. |
| Standalone declaration | `{% include "setup.md#requirements" %}` | Insert a file or section. A single tag is complete. |
| Container | `{% note %}` … `{% endnote %}` | Give a block of Markdown a role. |

Each declaration has a known shape. For example, `include` takes a quoted path and `tab` opens a block with a title. Close a block by prefixing its name with `end`. The two closing tags `endtab` and `endtabs` have distinct meanings.

## Example topic

```markdown
# Install {{ product.name }}

Read the [requirements](setup.md#requirements) before installing.

{% tabs %}

{% tab title="Linux" %}

{% include "linux.md" %}

{% endtab %}

{% tab title="macOS" %}

{% include "macos.md" %}

{% endtab %}

{% endtabs %}

{% when edition="enterprise" %}

{% warning title="License activation" %}

Save your license key before restarting.

{% endwarning %}

{% endwhen %}
```

Keep block tags on their own lines. For the most readable result in a plain Markdown viewer, align tags at the left margin and leave blank lines between blocks. Named closing tags express nesting. Four leading spaces after a blank line can turn a tag into a code block.

## Proposed behavior

- **Values.** Read a named value such as `product.name` and insert it as plain text. A value cannot introduce other declarations.
- **Includes.** Resolve the quoted path relative to the file containing the declaration. Keep the original source location of included content for links and diagnostics. Reject circular includes and show the chain of files involved.
- **Conditions.** A block such as `{% when edition="enterprise" %}` applies to books whose edition matches the given value. Multiple attributes must all match.
- **Containers.** A `tabs` block contains one or more `tab` blocks. Each `tab` has a title and accepts Markdown content. Notes and warnings may have a title.
- **Code.** Preserve inline code, indented code blocks and fenced examples literally, including diagram source. Recognize declarations only outside those regions.

The language supports named data and a fixed set of declarations. It excludes assignments, loops, macros, function calls, filters and arbitrary expressions. Authors can document Jinja itself by placing examples in code spans or fences.

## Diagnostics

Suppose the first tab in the example ends with `{% endtabs %}` by mistake. The diagnostic should point to both the unexpected tag and the block it would leave open.

```text
install.md:11  Unexpected {% endtabs %}
install.md:7   The tab opened here still needs {% endtab %}.
```

Report unknown declarations, missing values and unresolved includes at their source locations before writing output. The release plan determines when each declaration becomes available.
