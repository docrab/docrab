# Publish with {{ product.name }}

Review [REQ-001](specs/build.md#req-001) before publishing.

{% include "guides/preflight.md#checks" %}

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

{% when edition="enterprise" platform="linux" %}

{% warning title="Shared runner" %}

Publish only from the protected release job.

{% endwarning %}

{% endwhen %}

{% details title="How to write an include" %}

The text `{{ example.name }}` below is part of an example.

```markdown
{{ example.name }}
{% include "example-only.md" %}
```

{% enddetails %}
