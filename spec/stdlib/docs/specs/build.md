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

{% acceptance %}

Compare the site with the last successful build. File names and bytes match exactly.

{% endacceptance %}

{% endrequirement %}
