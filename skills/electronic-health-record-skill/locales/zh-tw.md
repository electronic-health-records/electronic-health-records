# 使用 Electronic Health Record

> 機器翻譯,尚未經母語者審閱。如與英文版 `SKILL.md` 有任何出入,以英文版為準。命令、路徑、設定名稱和程式碼在所有語言中都保持英文。
> 說明:如何安裝、執行和使用 Electronic Health Record——一個開源的、只追加的、可審計的患者記錄系統,具備 FHIR R4、可解釋的患者身份匹配、Rust API 和 SvelteKit 臨床醫生介面。適用於有人想啟動 API 或介面、試用匹配器、呼叫 REST API、瞭解哪些已建成哪些尚未建成,或排查啟動或登入問題。它是釋出前的腳手架,不可用於臨床。不適用於修改程式碼(請參見 electronic-health-record-maintainer-skill)。

**不可用於臨床。** 本倉庫是釋出前的腳手架(里程碑 M0)。切勿輸入真實的患者資料,也切勿稱其已獲認證、合規或經過臨床驗證。現有內容的統計數字見 `spec/14-implementation-status.md`(由 `scripts/generate-status.sh` 生成)。已建置哪些內容,以各專案自己的規格說明為準;通往生產環境的路徑見 `governance/production-readiness.md`。如果本技能與文件不一致,以文件為準。

## 它是什麼

一個電子健康記錄系統:記錄是**只追加的**(臨床資料沒有刪除路徑;`audit_events` 由資料庫觸發器保護),每一次讀取和寫入都**經過審計**(雜湊鏈),患者身份匹配是**可解釋的**:它會說明為什麼兩條記錄看起來是同一個人,並且在不確定時拒絕,而不是猜測。
同一個倉庫裡有十個專案:

| 目錄 | 內容 |
|---|---|
| `electronic-health-record-service-with-rust/` | 基於 PostgreSQL 19 的 Axum 和 `axa` REST(及 FHIR)API |
| `electronic-health-record-matcher-with-rust/` | 純 Rust 庫;`Patient` 身份型別和匹配引擎 |
| `electronic-health-record-ui-with-svelte/` | SvelteKit 3 / Svelte 5 臨床醫生介面,帶有後端代理(backend-for-frontend) |
| `modules/revenue-cycle-management-service/` | 收入週期管理(計費):一個 Rust 庫、一個 Axum 服務和一個 SvelteKit 介面;獨立運作,記錄不使用它 |
| `modules/clinical-decision-support/` | 臨床決策支援:NEWS2、規則引擎、CDS Hooks 服務和介面;獨立運作,記錄不使用它;尚無臨床醫師審閱 |
| `modules/intensive-care-unit/` | 加護病房：SOFA、CAM-ICU、ICU Liberation 組合式照護與已驗證讀數規則，提供純 Rust 函式庫、小型服務與使用者介面；僅限成人；獨立運作，病歷系統不使用；尚無臨床醫師審閱 |
| `modules/care-pathway/` | 臨床照護路徑識別資訊（非路徑內容）的登錄庫，具可解釋的重複比對；比對函式庫、服務與介面；獨立運作，病歷不使用它；未經任何臨床醫師審閱 |
| `modules/laboratory/`, `modules/pharmacy/`, `modules/emergency-department/`, `modules/operating-theatre/`, `modules/maternity-neonatal/`, `modules/paediatrics/`, `modules/task-management/`, `modules/patient-flow/`, `modules/vaccinations/`, `modules/nutrition/` | 十個由純 Rust 規則組成的小模組(檢驗、藥局、急診科、手術室、產科與新生兒、兒科、任務管理與交班、病人流動、疫苗接種、營養);未內建任何臨床內容;獨立運作,病歷紀錄只使用其規格中列出的模組;尚無臨床醫師審閱 |
| `modules/oncology/`, `modules/histology/`, `modules/pathology/`, `modules/gerontology/`, `modules/psychology/`, `modules/radiology/`, `modules/neurology/`, `modules/virology/`, `modules/haematology/`, `modules/gynaecology/`, `modules/urology/` | 另外十一個,每個專科一個(腫瘤學、組織學、病理學、老年學、心理學、放射學、神經學、病毒學、血液學、婦科學、泌尿外科學);未內建任何臨床內容;病歷紀錄不使用它們;尚無臨床醫師審閱 |
| `modules/nephrology/`, `modules/physiology/`, `modules/kinesiology/`, `modules/immunology/` | 另外四個(腎臟病學、生理學、運動學、免疫學);未內建任何臨床內容;病歷紀錄不使用它們;尚無臨床醫師審閱 |
| `modules/dermatology/`, `modules/ophthalmology/`, `modules/gastroenterology/`, `modules/cardiology/`, `modules/endocrinology/`, `modules/otolaryngology/`, `modules/neonatology/`, `modules/rheumatology/` | 另外八個(皮膚科學、眼科學、腸胃病學、心臟病學、內分泌學、耳鼻喉科學、新生兒學、風濕病學);未內建任何臨床內容;病歷紀錄不使用它們;尚無臨床醫師審閱 |
| `modules/anaesthetics/`, `modules/obstetrics/`, `modules/geriatrics/` | 另外三個(麻醉、產科、老年醫學);未內建任何臨床內容;病歷紀錄不使用它們;尚無臨床醫師審閱 |
| `modules/physical-therapy/`, `modules/hormone-therapy/`, `modules/occupational-therapy/`, `modules/speech-therapy/`, `modules/respiratory-therapy/`, `modules/cognitive-behaviour-therapy/`, `modules/chemotherapy/`, `modules/radiotherapy/`, `modules/immunotherapy/`, `modules/acupuncture/` | 另外十個(物理治療、荷爾蒙治療、職能治療、語言治療、呼吸治療、認知行為治療、化學治療、放射治療、免疫治療、針灸);未內建任何臨床內容;病歷紀錄不使用它們;尚無臨床醫師審閱 |
| `modules/patient-administration-system/` | 病患管理:預約、候診名單和提醒;一個 Axum 服務、一個介面和兩個病患應用程式;屬行政用途,非臨床;獨立運作,記錄不使用它;尚無臨床安全官審閱 |
| `electronic-health-record-mobile-app-with-swift/`, `...-with-kotlin/` | 基於 Lily Design System 的 iOS 和 Android 腳手架 |

## 執行

需要帶 Compose 的 Podman(不是 Docker),或 Rust 1.101.0 加 PostgreSQL 19;介面需要 Node 26 和 pnpm。

```sh
# Quickest way to try the full stack locally with sign-in and 24 synthetic patients (tutorials 1–8 in docs/tutorials/):
sh scripts/try-it.sh up      # open http://127.0.0.1:4310 and sign in as it prints
sh scripts/try-it.sh down    # stop it and delete its data

# Or API with its database. Login is ON: the API refuses to start without the keys that verify tokens.
POSTGRES_PASSWORD=change-me EHR_PASETO_KEYS_URL=https://auth.example.com/.well-known/paseto-keys \
  podman compose up -d --build --wait
curl -fsS http://127.0.0.1:1241/_health/live      # use 127.0.0.1: localhost may resolve to ::1 and reach another project

# UI is the compose profile `ui` (http://localhost:3000), or from source against a running API:
cd electronic-health-record-ui-with-svelte && pnpm install && pnpm dev

# Try the matcher alone: compare two patient JSON files and read the explanation
cd electronic-health-record-matcher-with-rust && cargo run -- a.json b.json
```

- 開發用的 Keycloak,以及 Podman 下獨立的 Postgres 和 Redis:`operations/keycloak/README.md`、`scripts/podman-postgres.sh`、`scripts/podman-redis.sh`、`scripts/keycloak-dev-token.sh`。
- 設定使用 `EHR_` 字首(`EHR_PASETO_KEYS_URL`、`EHR_KEYCLOAK_URL`、`EHR_REDIS_URL`……);服務的 `AGENTS.md` 和 `compose.yaml` 列出了它們。`electronic-health-record check` 無需資料庫即可驗證 `axa` 的設定。
- 登入是強制的;只有在 `development`、`test` 和 `container-dev` 中才可以關閉。生產環境中關閉登入會被拒絕。
- API 映象要編譯兩個 FHIR crate,需要約 16 GB 或更多記憶體的 Podman 虛擬機器,否則 `rustc` 會被終止。

## 使用 API

- API 在 `/api` 下沒有版本號;用 `Accepts-version` 請求頭選擇版本。不存在 `/api/v1`。
- 傳送 `Authorization: Bearer <token>`:以 `v4.` 開頭的令牌是 PASETO 令牌,其他的交給 Keycloak。呼叫者能做什麼只取決於令牌的 `role` 屬性。
- 每條路由在服務的 `src/routes.rs` `TABLE` 中都有一行。不在其中的路由對所有人返回 `403`。路由在 `spec/09-api-surface.md` 中說明;執行中的服務提供 OpenAPI。
- `POST /api/patients/compare` 解釋患者匹配;患者以只追加版本的形式被建立、讀取、更新和搜尋;同意可以對指定角色隱藏患者的身份。
- FHIR R4 (`/fhir/R4`), FHIR R5 (`/fhir/R5`, read-only), HL7 v2 ADT (MLLP), SNOMED CT (`src/interop`): `spec/09-api-surface.md`, `spec/14-implementation-status.md`.

## 產品這樣做是有意的,所以不要去"修復"

- **缺失的證據是帶原因的 `null`,絕不是零**,缺失的欄位會阻止自動患者關聯,絕不會算作一致。
- **沒有任何東西會被刪除。** 更正是一個新版本("錄入有誤",並附原因)。
- **匹配器的拒絕是有意的。** 不確定的匹配是附帶理由的建議,不是關聯。
- 翻譯(例如威爾士語)在母語者審閱之前都是機器翻譯(`governance/translation-review.md`)。

## 無法工作時

- 無法啟動:缺少令牌金鑰或金鑰網址,或在生產環境中關閉了登入。錯誤資訊會指出是哪項設定。
- `401` 並帶有 `keycloak: ... InvalidSignature`:常常是 Podman 虛擬機器時鐘偏差,令牌一簽發就已過期。比較 `date -u +%s` 與 `podman exec <container> date -u +%s`;用 `podman machine ssh "sudo date -u -s @$(date -u +%s)"` 重置。
- 看似新增的路由返回 `403`:它在路由表中沒有對應行,或角色缺少許可權。
- 埠 5432、6379 或 4173 被佔用:用 `TEST_DB_PORT`、`TEST_REDIS_PORT`、`PW_PORT` 覆蓋(見根目錄的 `AGENTS.md`)。
- 健康探針:`/_health/live`。

## 文件在哪裡

`README.md`、`spec/index.md`(規範)、`docs/index.md`(質量支柱:安全、隱私、保密、可審計性、互操作性)、`operations/`、`governance/`、`plan.md`(研究與決策)、`tasks.md`(待辦事項)、`CHANGELOG.md`(每條記錄都說明了哪些未經驗證)、`llms.txt`(列出每一份文件)。要修改倉庫,請使用 `electronic-health-record-maintainer-skill`。

## 其他語言

本技能還有另外 25 種語言版本,位於本檔案旁邊的 `locales/<locale>.md` 中:`ar-001 bn-001 cy-001 da-001 de-001 es-001 et-001 fi-001 fr-001 hi-001 id-001 is-001 it-001 ja-001 ko-001 nl-001 pt-001 pt-pt ru-001 sv-001 sw-001 th-001 tr-001 ur-001 vi-001 zh-001 zh-tw`。
地區性語言環境讀取其語言的 `-001` 檔案(`es-mx` 讀取 `es-001`),但 `pt-pt` 和 `zh-tw` 有各自的檔案。如果對方用其中某種語言與你交流,請同時閱讀相應的檔案。這些翻譯是**機器翻譯,尚未經母語者審閱**;如有出入,以英文原文為準。命令、路徑、設定名稱和程式碼在每種語言中都保持英文。
