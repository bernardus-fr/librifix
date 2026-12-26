Third Party Software Used in Librifix
====================================

This project uses the following third-party software:

1. **BeautifulSoup 4** (not included, installed separately):
   - License: MIT License
   - BeautifulSoup is a library for parsing HTML and XML documents.
   - URL: https://www.crummy.com/software/BeautifulSoup/

2. **EPUBCheck 5.2.0** (included in `utils/epubcheck-5.2.0`):
   - License: BSD 3-Clause License, see [LICENSE.txt](utils/epubcheck-5.2.0/LICENSE.txt)
   - Copyright © 2007 Adobe Systems Incorporated
   - Copyright © 2008 IDPF
   - Copyright © 2017 W3C (MIT, ERCIM, Keio, Beihang)
   - EPUBCheck is a tool to validate EPUB files. It is run as a separate program.
   - URL: https://github.com/w3c/epubcheck

EPUBCheck itself includes Java libraries under their own licenses (Apache 2.0, BSD 3-Clause, MIT, MPL 2.0, W3C, Unicode/ICU...). They are listed in [THIRD-PARTY.txt](utils/epubcheck-5.2.0/THIRD-PARTY.txt), and copies of the licenses are in [licenses](utils/epubcheck-5.2.0/licenses/). The Unicode/ICU license is inside `lib/icu4j-72.1.jar`.
