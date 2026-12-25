# Translation review register

Translations are machine-written until a speaker reviews them. **Never claim a translation is reviewed** unless its row below names the reviewer and the date. `tests/unit/translation-register.test.ts` checks that every locale in `src/lib/locales.ts` has exactly one row, that a status is `source`, `machine-written` or `reviewed`, and that `reviewed` names a reviewer and a date. `tests/unit/translations.test.ts` checks that every translated key is present in every locale, differs from English and keeps its placeholders.

Turkish (`tr-001`, and `tr-tr` reading it), Thai (`th-001`, and `th-th` reading it), Estonian (`et-001`, and `et-ee` reading it), Finnish (`fi-001`, and `fi-fi` reading it), Icelandic (`is-001`, and `is-is` reading it; all five since 2026-12-23), Urdu (`ur-001`, and `ur-in` and `ur-pk` reading it, right to left), Danish (`da-001`, and `da-dk` and `da-gl` reading it), Italian (`it-001`, and `it-it` reading it), Portuguese (`pt-001`, and `pt-br` and `pt-pt` reading it), German (`de-001`, and `de-at` and `de-de` reading it), Vietnamese (`vi-001`, and `vi-vn` reading it), Dutch (`nl-001`, and `nl-nl` reading it), Swedish (`sv-001`, and `sv-se` reading it), Swahili (`sw-001`, and `sw-tz` reading it), Korean (`ko-001`, and `ko-kr` reading it), Japanese (`ja-001`, and `ja-jp` reading it), Indonesian (`id-001`, and `id-id` and `id-my` reading it), Bengali (`bn-001`, and `bn-bd` and `bn-in` reading it), Russian (`ru-001`, and `ru-by` and `ru-ru` reading it), French (`fr-001`, and `fr-ca` and `fr-fr` reading it), Spanish (`es-001`, and `es-es` and `es-mx` reading it), Arabic (`ar-001`, and `ar-dz` and `ar-eg` reading it, all right to left) and Welsh (`cy-001`, and `cy-gb` and `cy-ar` reading it) have the whole UI in a machine-written table (`src/lib/strings.cy.ts`, since 2026-11-09, WL-8), and every page in it says, in Welsh and in English, that the words were translated by machine and no speaker has checked them, with a link to the same page in English (H-051). `REVIEW` in `src/lib/i18n.ts` must agree with this register. The other locales translate one surface, the access-log filter form on `/my-record` (`src/lib/translations.ts`), and fall back to English for everything else. The clinical wording in English (notices, grounds, allergy and vital-sign text) is also unreviewed by a clinician.

The matcher's conflict words (`electronic-health-record-matcher-with-rust/src/messages.rs`, WL-9) are machine-written and unreviewed in all 66 locales, `zh-tw` and `pt-pt` with their own tables; they are not rows below because that table is the UI's. The same holds for the service's 52 fixed error sentences (`electronic-health-record-service-with-rust/src/messages.rs`), and for the Android app's nineteen words and its words for a multiple birth (MB-1) (`electronic-health-record-mobile-app-with-kotlin/core/src/main/kotlin/org/electronichealthrecord/core/StringsTables.kt`, the same words as the iOS app's), and for the user skill's and the maintainer skill's twenty-five translations each (`skills/electronic-health-record-skill/locales/` and `skills/electronic-health-record-maintainer-skill/locales/`, 27 files each, shape-checked by `scripts/check-skill-locales.py`), and for the iOS app's nineteen words and its words for a multiple birth (MB-1) (`electronic-health-record-mobile-app-with-swift/Sources/EHRCore/StringsTables.swift`): eleven are copied from the UI's tables and carry their status, two exist only in the app.

| Locale | Translated surfaces | Status | Reviewer | Date |
| --- | --- | --- | --- | --- |
| ar-001 | whole UI (`src/lib/strings.ar.ts`) | machine-written | none | none |
| ar-dz | reads `ar-001` | machine-written | none | none |
| ar-eg | reads `ar-001` | machine-written | none | none |
| bn-001 | whole UI (`src/lib/strings.bn.ts`) | machine-written | none | none |
| bn-bd | reads `bn-001` | machine-written | none | none |
| bn-in | reads `bn-001` | machine-written | none | none |
| cy-001 | the whole UI: every key of `STRINGS` (`src/lib/strings.cy.ts`, WL-8), and the access-log filter form | machine-written | none | none |
| de-001 | whole UI (`src/lib/strings.de.ts`) | machine-written | none | none |
| de-at | reads `de-001` | machine-written | none | none |
| de-de | reads `de-001` | machine-written | none | none |
| en-001 | source language | source | n/a | n/a |
| en-gb | reads `en-001` unchanged (British spelling is the source's) | machine-written | none | none |
| en-us | reads `en-001` with American spelling swaps (`REGION_WORDS`, `src/lib/i18n.ts`) | machine-written | none | none |
| es-001 | whole UI (`src/lib/strings.es.ts`) | machine-written | none | none |
| es-es | reads `es-001` | machine-written | none | none |
| es-mx | reads `es-001` | machine-written | none | none |
| fr-001 | whole UI (`src/lib/strings.fr.ts`) | machine-written | none | none |
| fr-ca | reads `fr-001` | machine-written | none | none |
| fr-fr | reads `fr-001` | machine-written | none | none |
| hi-001 | the whole UI: every key of `STRINGS` (`src/lib/strings.hi.ts`, WL-8), and the access-log filter form, conflict, refusal and problem words | machine-written | none | none |
| cy-ar | reads `cy-001` | machine-written | none | none |
| cy-gb | reads `cy-001` | machine-written | none | none |
| hi-in | reads `hi-001` | machine-written | none | none |
| hi-np | reads `hi-001` | machine-written | none | none |
| id-001 | whole UI (`src/lib/strings.id.ts`) | machine-written | none | none |
| id-id | reads `id-001` | machine-written | none | none |
| id-my | reads `id-001` | machine-written | none | none |
| ja-001 | whole UI (`src/lib/strings.ja.ts`) | machine-written | none | none |
| ja-jp | reads `ja-001` | machine-written | none | none |
| ko-001 | whole UI (`src/lib/strings.ko.ts`) | machine-written | none | none |
| ko-kr | reads `ko-001` | machine-written | none | none |
| sw-001 | whole UI (`src/lib/strings.sw.ts`) | machine-written | none | none |
| sw-tz | reads `sw-001` | machine-written | none | none |
| sv-001 | whole UI (`src/lib/strings.sv.ts`) | machine-written | none | none |
| sv-se | reads `sv-001` | machine-written | none | none |
| nl-001 | whole UI (`src/lib/strings.nl.ts`) | machine-written | none | none |
| nl-nl | reads `nl-001` | machine-written | none | none |
| pt-001 | whole UI (`src/lib/strings.pt.ts`) | machine-written | none | none |
| pt-br | reads `pt-001` | machine-written | none | none |
| pt-pt | reads `pt-001`, with European word swaps | machine-written | none | none |
| ur-001 | whole UI (`src/lib/strings.ur.ts`) | machine-written | none | none |
| ur-in | reads `ur-001` | machine-written | none | none |
| ur-pk | reads `ur-001` | machine-written | none | none |
| da-001 | whole UI (`src/lib/strings.da.ts`) | machine-written | none | none |
| da-dk | reads `da-001` | machine-written | none | none |
| da-gl | reads `da-001` | machine-written | none | none |
| tr-001 | whole UI (`src/lib/strings.tr.ts`) | machine-written | none | none |
| tr-tr | reads `tr-001` | machine-written | none | none |
| th-001 | whole UI (`src/lib/strings.th.ts`) | machine-written | none | none |
| th-th | reads `th-001` | machine-written | none | none |
| et-001 | whole UI (`src/lib/strings.et.ts`) | machine-written | none | none |
| et-ee | reads `et-001` | machine-written | none | none |
| fi-001 | whole UI (`src/lib/strings.fi.ts`) | machine-written | none | none |
| fi-fi | reads `fi-001` | machine-written | none | none |
| is-001 | whole UI (`src/lib/strings.is.ts`) | machine-written | none | none |
| is-is | reads `is-001` | machine-written | none | none |
| it-001 | whole UI (`src/lib/strings.it.ts`) | machine-written | none | none |
| it-it | reads `it-001` | machine-written | none | none |
| vi-001 | whole UI (`src/lib/strings.vi.ts`) | machine-written | none | none |
| vi-vn | reads `vi-001` | machine-written | none | none |
| ru-001 | whole UI (`src/lib/strings.ru.ts`) | machine-written | none | none |
| ru-by | reads `ru-001` | machine-written | none | none |
| ru-ru | reads `ru-001` | machine-written | none | none |
| zh-001 | the whole UI: every key of `STRINGS` (`src/lib/strings.zh.ts`, WL-8), and the access-log filter form, conflict, refusal and problem words | machine-written | none | none |
| zh-cn | reads `zh-001` (simplified) | machine-written | none | none |
| zh-tw | the whole UI in traditional characters, converted from `zh-001` with OpenCC s2twp (`src/lib/strings.zhtw.ts`), and its own form, conflict, refusal and problem words | machine-written | none | none |
