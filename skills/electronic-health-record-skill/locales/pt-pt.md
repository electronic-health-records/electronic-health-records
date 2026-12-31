# Utilizar o Electronic Health Record

> Tradução automática, não revista por nenhum falante. Se divergir do `SKILL.md` em inglês, vale o inglês. Os comandos, os caminhos, os nomes das definições e o código ficam em inglês em todas as línguas.
> Descrição: como instalar, executar e utilizar o Electronic Health Record, um processo clínico eletrónico de código aberto, só de acrescento e auditado, com FHIR R4, emparelhamento explicável da identidade do utente, uma API em Rust e uma interface clínica em SvelteKit. Utilize quando alguém quiser arrancar a API ou a interface, experimentar o emparelhador, chamar a API REST, ler o que está e o que não está construído, ou diagnosticar um problema de arranque ou de início de sessão. É uma estrutura inicial anterior à publicação, não para uso clínico. Não serve para alterar o código (veja electronic-health-record-maintainer-skill).

**NÃO É PARA USO CLÍNICO.** O repositório é uma estrutura inicial anterior à publicação (marco M0). Nunca introduza dados reais de utentes e nunca o descreva como certificado, conforme ou validado clinicamente. As contagens do que existe estão em `spec/14-implementation-status.md` (gerado por `scripts/generate-status.sh`). A especificação de cada projeto diz o que está construído; o caminho até à produção está em `governance/production-readiness.md`. Se esta competência e um documento discordarem, vale o documento.

## O que é

Um processo clínico eletrónico cujo registo é **só de acrescento** (não há caminho para apagar dados clínicos; `audit_events` é protegida por acionadores da base de dados), em que cada leitura e cada escrita é **auditada** (encadeamento por hash), e cujo emparelhamento da identidade do utente é **explicável**: diz porque é que dois registos parecem a mesma pessoa e recusa em vez de adivinhar.
Dez projetos vivem num só repositório:

| Diretório | O que é |
|---|---|
| `electronic-health-record-service-with-rust/` | API REST (e FHIR) com Axum e `axa` sobre o PostgreSQL 19 |
| `electronic-health-record-matcher-with-rust/` | biblioteca Rust pura; o tipo de identidade `Patient` e o motor de emparelhamento |
| `electronic-health-record-ui-with-svelte/` | interface clínica SvelteKit 3 / Svelte 5 com um proxy da interface (backend-for-frontend) |
| `modules/revenue-cycle-management-service/` | gestão do ciclo de receitas (faturação): uma biblioteca Rust, um serviço Axum e uma interface SvelteKit; independente, o registo não a usa |
| `modules/clinical-decision-support/` | apoio à decisão clínica: NEWS2, um motor de regras, um serviço CDS Hooks e uma interface; independente, o registo não o usa; nenhum clínico o reviu |
| `modules/intensive-care-unit/` | Cuidados intensivos: SOFA, CAM-ICU, o pacote ICU Liberation e a regra das leituras validadas, como biblioteca Rust pura, um serviço pequeno e uma interface; só adultos; autónomo, o processo clínico não a utiliza; nenhum clínico a reviu |
| `modules/care-pathway/` | um registo de identidades de percursos clínicos de cuidados (não do conteúdo) com deteção de duplicados explicável; comparador, serviço e interface; autónomo, o processo clínico não o utiliza; nenhum clínico o reviu |
| `modules/laboratory/`, `modules/pharmacy/`, `modules/emergency-department/`, `modules/operating-theatre/`, `modules/maternity-neonatal/`, `modules/paediatrics/`, `modules/task-management/`, `modules/patient-flow/`, `modules/vaccinations/`, `modules/nutrition/` | Dez módulos pequenos de regras em Rust puro (laboratório, farmácia, serviço de urgência, bloco operatório, maternidade e neonatologia, pediatria, gestão de tarefas e passagem de turno, fluxo de doentes, vacinação, nutrição); sem conteúdo clínico incorporado; autónomos, o processo clínico usa apenas os que a sua especificação nomeia; nenhum clínico os reviu |
| `modules/oncology/`, `modules/histology/`, `modules/pathology/`, `modules/gerontology/`, `modules/psychology/`, `modules/radiology/`, `modules/neurology/`, `modules/virology/`, `modules/haematology/`, `modules/gynaecology/`, `modules/urology/` | Mais onze, um por especialidade (oncologia, histologia, patologia, gerontologia, psicologia, radiologia, neurologia, virologia, hematologia, ginecologia, urologia); sem conteúdo clínico incorporado; o processo clínico não os usa; nenhum clínico os reviu |
| `modules/nephrology/`, `modules/physiology/`, `modules/kinesiology/`, `modules/immunology/` | Mais quatro (nefrologia, fisiologia, cinesiologia, imunologia); sem conteúdo clínico incorporado; o processo clínico não os usa; nenhum clínico os reviu |
| `modules/dermatology/`, `modules/ophthalmology/`, `modules/gastroenterology/`, `modules/cardiology/`, `modules/endocrinology/`, `modules/otolaryngology/`, `modules/neonatology/`, `modules/rheumatology/` | Mais oito (dermatologia, oftalmologia, gastrenterologia, cardiologia, endocrinologia, otorrinolaringologia, neonatologia, reumatologia); sem conteúdo clínico incorporado; o processo clínico não os usa; nenhum clínico os reviu |
| `modules/anaesthetics/`, `modules/obstetrics/`, `modules/geriatrics/` | Mais três (anestesia, obstetrícia, geriatria); sem conteúdo clínico incorporado; o processo clínico não os usa; nenhum clínico os reviu |
| `modules/physical-therapy/`, `modules/hormone-therapy/`, `modules/occupational-therapy/`, `modules/speech-therapy/`, `modules/respiratory-therapy/`, `modules/cognitive-behaviour-therapy/`, `modules/chemotherapy/`, `modules/radiotherapy/`, `modules/immunotherapy/`, `modules/acupuncture/` | Mais dez (fisioterapia, terapia hormonal, terapia ocupacional, terapia da fala, terapia respiratória, terapia cognitivo-comportamental, quimioterapia, radioterapia, imunoterapia, acupuntura); sem conteúdo clínico incorporado; o processo clínico não os usa; nenhum clínico os reviu |
| `modules/patient-administration-system/` | administração de doentes: consultas, listas de espera e lembretes; um serviço Axum, uma interface e duas aplicações para doentes; administrativo, não clínico; independente, o registo não o usa; nenhum responsável pela segurança clínica o reviu |
| `electronic-health-record-mobile-app-with-swift/`, `...-with-kotlin/` | estruturas iniciais de iOS e Android sobre o Lily Design System |

## Executar

É preciso Podman com Compose (não Docker), ou Rust 1.101.0 mais PostgreSQL 19; Node 26 e pnpm para a interface.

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

- Um Keycloak de desenvolvimento, mais Postgres e Redis autónomos no Podman: `operations/keycloak/README.md`, `scripts/podman-postgres.sh`, `scripts/podman-redis.sh`, `scripts/keycloak-dev-token.sh`.
- As definições usam o prefixo `EHR_` (`EHR_PASETO_KEYS_URL`, `EHR_KEYCLOAK_URL`, `EHR_REDIS_URL`, ...); o `AGENTS.md` do serviço e o `compose.yaml` listam-nas. `electronic-health-record check` valida as definições do `axa` sem base de dados.
- O início de sessão é obrigatório; só pode estar desligado em `development`, `test` e `container-dev`. A produção com o início de sessão desligado é recusada.
- A imagem da API compila dois crates FHIR e precisa de uma máquina virtual do Podman com cerca de 16 GB ou mais, ou o `rustc` é terminado.

## Utilizar a API

- A API não tem versão em `/api`; escolhe-se a versão com o cabeçalho de pedido `Accepts-version`. Não existe `/api/v1`.
- Envie `Authorization: Bearer <token>`: um token `v4.` é um token PASETO, qualquer outro vai para o Keycloak. O que quem chama pode fazer vem apenas do atributo `role` do token.
- Cada rota tem uma linha no `TABLE` de `src/routes.rs` do serviço. Uma rota que não esteja nele responde `403` a todos. As rotas estão descritas em `spec/09-api-surface.md`; o serviço em execução serve o OpenAPI.
- `POST /api/patients/compare` explica um emparelhamento de utentes; os utentes são criados, lidos, atualizados e pesquisados como versões só de acrescento; o consentimento pode ocultar a identidade de um utente a funções nomeadas.
- FHIR R4 (`/fhir/R4`), FHIR R5 (`/fhir/R5`, read-only), HL7 v2 ADT (MLLP), SNOMED CT (`src/interop`): `spec/09-api-surface.md`, `spec/14-implementation-status.md`.

## O que o produto faz, por isso não "corrija"

- **Evidência em falta é `null` com um motivo, nunca zero**, e um campo em falta bloqueia uma ligação automática de utentes; nunca conta como concordância.
- **Nada é apagado.** Uma correção é uma nova versão ("registado por engano", com um motivo).
- **As recusas do emparelhador são deliberadas.** Um emparelhamento incerto é um conselho com motivos, não uma ligação.
- As traduções (por exemplo, para galês) são automáticas até um falante as rever (`governance/translation-review.md`).

## Quando não funciona

- Não arranca: faltam as chaves dos tokens ou o endereço das chaves, ou o início de sessão está desligado em produção. O erro indica a definição.
- `401` com `keycloak: ... InvalidSignature`: muitas vezes o relógio da máquina virtual do Podman está desfasado e os tokens já nascem expirados. Compare `date -u +%s` com `podman exec <container> date -u +%s`; reponha com `podman machine ssh "sudo date -u -s @$(date -u +%s)"`.
- `403` numa rota que parece nova: não tem linha na tabela de rotas, ou a função não tem a permissão.
- Porta 5432, 6379 ou 4173 ocupada: substitua com `TEST_DB_PORT`, `TEST_REDIS_PORT`, `PW_PORT` (veja o `AGENTS.md` da raiz).
- Sondas de saúde: `/_health/live`.

## Onde estão os documentos

`README.md`, `spec/index.md` (a especificação), `docs/index.md` (pilares de qualidade: segurança do utente, privacidade, segurança informática, auditabilidade, interoperabilidade), `operations/`, `governance/`, `plan.md` (pesquisa e decisões), `tasks.md` (trabalho pendente), `CHANGELOG.md` (cada entrada diz o que não foi verificado), `llms.txt` (todos os documentos listados). Para alterar o repositório, utilize `electronic-health-record-maintainer-skill`.

## Outras línguas

Esta competência também está escrita em mais 25 línguas, em `locales/<locale>.md` junto a este ficheiro: `ar-001 bn-001 cy-001 da-001 de-001 es-001 et-001 fi-001 fr-001 hi-001 id-001 is-001 it-001 ja-001 ko-001 nl-001 pt-001 pt-pt ru-001 sv-001 sw-001 th-001 tr-001 ur-001 vi-001 zh-001 zh-tw`.
Uma localização regional lê o ficheiro `-001` da sua língua (`es-mx` lê `es-001`), exceto `pt-pt` e `zh-tw`, que têm o seu próprio. Se a pessoa lhe escrever numa delas, leia também esse ficheiro. As traduções são **automáticas e não foram revistas** por um falante; este texto em inglês vale onde houver diferença. Os comandos, os caminhos, os nomes das definições e o código ficam em inglês em todas as línguas.
