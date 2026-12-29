# Licensing and sources

## The artworks

Every work in the catalogue is meant to be in the public domain: its artist
died more than 70 years ago, which is the longest general copyright term in
the EU and most other countries. `fom validate` checks this against
`artist.died` and flags works that do not meet it.

Works whose artist or date is not yet known are marked `rights.artwork:
unknown` and should be identified before the catalogue is published.

## The reproductions

A photograph of a painting can carry its own rights, depending on the country
and the photographer. The catalogue records, for each image, where it came from
and on what terms (`rights.reproduction`):

| Value | Meaning |
|---|---|
| `cc0` | The museum dedicated the image to the public domain (for example the National Gallery of Art, the Metropolitan Museum and the Rijksmuseum open-access programmes). |
| `public_domain_mark` | Marked as free of known copyright by the provider. |
| `pd_art` | A faithful photograph of a two-dimensional public-domain work, as hosted on Wikimedia Commons. In the EU such reproductions are not protected (Article 14 of the Directive on Copyright in the Digital Single Market), and in the US they are not protected either (*Bridgeman v. Corel*). Some other countries may differ. |
| `cc_by`, `cc_by_sa` | Licensed with attribution (and share-alike); the credit line must be shown. |
| `unknown` | The source was not recorded. Find and record a source before publishing. |

`rights.credit` holds the credit line the provider asks for. The Web UI shows
it with each work.

## The crop

Images are cropped to 16:9 and scaled to 3840×2160. Where it is known, the crop
is recorded in `image.crop` in the source's pixels, so the image can be rebuilt
from the source.

## Credits

**Frame of Mind RS** is based on the original **[Frame of Mind](https://github.com/fjwillemsen/frame-of-mind)** project by **fjwillemsen**.

## This repository

- Code: MIT ([LICENSE](../LICENSE)).
- Catalogue metadata and descriptions: CC0 1.0 ([catalog/LICENSE](../catalog/LICENSE)).

## Copyright Disclaimer

This document is not legal advice. Copyright and reproduction laws vary by country. Users are solely responsible for verifying the copyright status and legal compliance of any catalog images, third-party sources, or personal photos they download, host, upload, or display with this software. The maintainers assume no liability for any copyright claims or legal issues arising from the use of any images.
