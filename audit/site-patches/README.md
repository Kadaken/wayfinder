# Website changes

These patches are for the separate website checkout. They were exercised
against a read-only copy of its available source at `191daf1`. The audit
reference revision was unavailable in that checkout. Check the patches
against the website branch used for the next release.

Apply `download-label.patch` before `installer-guidance.patch`.
`privacy-disclosure.patch` adds the Wayfinder notice.
`download-privacy.patch` changes both public download counter views.

Run `node test-site.mjs SITE_CHECKOUT label` and
`node test-site.mjs SITE_CHECKOUT privacy` against the patched checkout.
Run the staged-download digest check in [the release checklist](../RELEASE.md)
with the three files from the website deployment staging directory.
