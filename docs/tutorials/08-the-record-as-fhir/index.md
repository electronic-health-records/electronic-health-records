# Tutorial 8: the record as FHIR

In this tutorial you read and write the record through its FHIR R4 interface with `curl`: what the server says it
can do, a patient as a FHIR resource, a search that comes back as a `Bundle`, an empty list that is not "none",
and a change that names the version it changes. It is for someone who will connect another system, or who is
learning FHIR and wants a server that answers. The [FHIR learning path](../../learning/fhir.md) puts it in order with
reading and exercises.

**Not for clinical use. Development only.** Made-up people on your own machine.

Run as written on 2026-12-13 on macOS with Podman 5, on the stack of tutorial 2: every command block was taken from
this page and run in order on a new stack. **Not tried:** Linux, Windows, a second run on the same stack (the create
in step 6 is then refused as a duplicate, which is step 6's point).

## What you need

The stack of [tutorial 2](../02-run-the-record/index.md) running. In a terminal at the repository root:

```sh
set -a; . ./.try-it/env; set +a
API=http://127.0.0.1:1241
TOKEN=$(sh scripts/keycloak-dev-token.sh dev.clinician)
```

FHIR is at `$API/fhir/R4`. Every route needs a token, as `/api` does, and every answer is JSON with a
`resourceType`. A refusal is an `OperationOutcome`, FHIR's error resource, not the RFC 9457 problem of `/api`.

## Step 1: what the server says it can do

A FHIR server describes itself in a `CapabilityStatement` at `/metadata`. This prints the FHIR version, then each
resource type with what you may do with it and the search parameters it reads:

```sh
curl -s -H "authorization: Bearer $TOKEN" "$API/fhir/R4/metadata" | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const b=JSON.parse(s);console.log(b.resourceType+" "+b.fhirVersion+" "+b.status);for(const r of b.rest[0].resource)console.log(r.type+": "+r.interaction.map(i=>i.code).join(",")+" ["+(r.searchParam||[]).map(p=>p.name).join(",")+"]")})'
```

```text
CapabilityStatement 4.0.1 draft
AllergyIntolerance: search-type [patient,verification-status]
AuditEvent: search-type [agent,patient,action,outcome,date]
Condition: read,search-type [patient,verification-status]
Device: read,search-type [patient]
Flag: search-type [patient]
Immunization: search-type [patient]
Observation: search-type [patient,status]
Patient: read,search-type,create,update [family,given,birthdate,identifier]
```

`4.0.1` is FHIR R4. `draft` is honest: this is a scaffold, and the statement is not a conformance claim. Only
`Patient` can be written here. Use `given` to narrow a search by `family`, `birthdate` or `identifier`. It matches
the start of a first or middle name. A search by `given` alone is refused.

## Step 2: a search is a Bundle, a read is a resource

A search answers with a `Bundle` of type `searchset`, each match an `entry`:

```sh
curl -s -H "authorization: Bearer $TOKEN" "$API/fhir/R4/Patient?family=SandboxAlder" | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const b=JSON.parse(s);console.log(b.resourceType+" "+b.type+" total "+b.total);for(const e of b.entry)console.log(e.resource.resourceType+" "+e.resource.name[0].family+" "+e.resource.birthDate+" "+e.resource.identifier[0].system)})'
```

```text
Bundle searchset total 1
Patient SandboxAlder 1930-01-01 https://fhir.nhs.uk/Id/nhs-number
```

The identifier's `system` is a URL that says which numbering it is from; a value without its system means nothing.
Keep the id and read that one patient. The version is in `meta.versionId` and in the `ETag` header:

```sh
ADA=$(curl -s -H "authorization: Bearer $TOKEN" "$API/fhir/R4/Patient?family=SandboxAlder" | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const b=JSON.parse(s);console.log(b.entry[0].resource.id)})')
curl -s -D - -o /dev/null -H "authorization: Bearer $TOKEN" "$API/fhir/R4/Patient/$ADA" | tr -d '\r' | grep -iE '^(HTTP|content-type|etag)'
```

```text
HTTP/1.1 200 OK
content-type: application/fhir+json; charset=utf-8
etag: W/"1"
```

## Step 3: a filter the server does not read is refused

FHIR lets a server ignore a search parameter it does not support. Here that is refused instead, because a search
for women called Alder that quietly returned every Alder would look filtered and not be:

```sh
curl -s -H "authorization: Bearer $TOKEN" "$API/fhir/R4/Patient?family=SandboxAlder&gender=female"
```

```text
{"issue":[{"code":"not-supported","diagnostics":"the search parameter gender is not supported","severity":"error"}],"resourceType":"OperationOutcome"}
```

## Step 4: an empty list is not "none"

Ada has an allergy recorded. Each entry's `search.mode` is `match`:

```sh
curl -s -H "authorization: Bearer $TOKEN" "$API/fhir/R4/AllergyIntolerance?patient=$ADA" | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const b=JSON.parse(s);for(const e of b.entry)console.log(e.search.mode+" "+e.resource.resourceType+" "+(e.resource.code&&e.resource.code.text))})'
```

```text
match AllergyIntolerance Penicillin
```

Birch has none recorded. The answer is not an empty bundle, which a receiving system could show as "no known
allergies": it carries an `OperationOutcome` entry, `search.mode` `outcome`, that says what the emptiness means:

```sh
BIRCH=$(curl -s -H "authorization: Bearer $TOKEN" "$API/fhir/R4/Patient?family=SandboxBirch" | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const b=JSON.parse(s);console.log(b.entry[0].resource.id)})')
curl -s -H "authorization: Bearer $TOKEN" "$API/fhir/R4/AllergyIntolerance?patient=$BIRCH" | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const b=JSON.parse(s);for(const e of b.entry)console.log(e.search.mode+" "+e.resource.issue[0].severity+" "+e.resource.issue[0].code+": "+e.resource.issue[0].diagnostics)})'
```

```text
outcome warning incomplete: No allergy information has been recorded. This does not mean the patient has no allergies.
```

"No known allergies" is a statement a clinician makes and records; the absence of a record is not one. The same
holds for vital signs and for needs (`Flag`).

## Step 5: an observation is codes and units

Vital signs are `Observation`s. What was measured is a LOINC code, and the unit a UCUM code, so another system
does not have to read English:

```sh
curl -s -H "authorization: Bearer $TOKEN" "$API/fhir/R4/Observation?patient=$ADA" | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const b=JSON.parse(s);for(const e of b.entry){const o=e.resource;console.log(o.code.coding[0].system+" "+o.code.coding[0].code+" = "+o.valueQuantity.value+" "+o.valueQuantity.code+" ("+o.status+")")}})' | sort | head -3
```

```text
http://loinc.org …
```

`8867-4` is heart rate and `8310-5` body temperature; look a code up at [loinc.org](https://loinc.org/). Which
measures a sandbox patient has varies, so the answer is not quoted whole.

## Step 6: a create, a change, and the version it changes

Create a patient from a FHIR resource. The answer is `201` with the new id in `Location`:

```sh
B='{"resourceType":"Patient","name":[{"family":"SandboxFhirLearner","given":["Fern"]}],"birthDate":"1971-06-21"}'
MADE=$(curl -s -D - -o /dev/null -H "authorization: Bearer $TOKEN" -H 'content-type: application/fhir+json' "$API/fhir/R4/Patient" -d "$B" | tr -d '\r' | grep -iE '^(HTTP|etag|location)')
echo "$MADE"
```

```text
HTTP/1.1 201 Created
etag: W/"1"
location: /fhir/R4/Patient/…
```

Sending the same person again is refused as a possible duplicate. This route has no override; a registration that
must go ahead anyway goes through `/api/patients` with a reason ([tutorial 3](../03-a-duplicate-and-a-merge/index.md)):

```sh
curl -s -H "authorization: Bearer $TOKEN" -H 'content-type: application/fhir+json' "$API/fhir/R4/Patient" -d "$B"
```

```text
{"issue":[{"code":"duplicate","diagnostics":"possible duplicate; register through /api/patients with an override reason","severity":"error"}],"resourceType":"OperationOutcome"}
```

A change (`PUT`) sends the whole resource and names, in `If-Match`, the version it was made from:

```sh
FERN=$(echo "$MADE" | sed -n 's|^location: /fhir/R4/Patient/||p')
U='{"resourceType":"Patient","id":"'$FERN'","name":[{"family":"SandboxFhirLearner","given":["Fern","Maria"]}],"birthDate":"1971-06-21"}'
curl -s -D - -o /dev/null -X PUT -H "authorization: Bearer $TOKEN" -H 'content-type: application/fhir+json' -H 'if-match: W/"1"' "$API/fhir/R4/Patient/$FERN" -d "$U" | tr -d '\r' | grep -iE '^(HTTP|etag)'
```

```text
HTTP/1.1 200 OK
etag: W/"2"
```

Send the same change again, still from version 1. Someone (you) has changed it since, so it is refused rather than
laid over a change its sender never saw:

```sh
curl -s -X PUT -H "authorization: Bearer $TOKEN" -H 'content-type: application/fhir+json' -H 'if-match: W/"1"' "$API/fhir/R4/Patient/$FERN" -d "$U"
```

```text
{"issue":[{"code":"conflict","diagnostics":"the Patient has changed; its current version is 2","severity":"error"}],"resourceType":"OperationOutcome"}
```

A FHIR element the record cannot hold is refused, not dropped, so a sender never believes it stored something it
did not:

```sh
curl -s -H "authorization: Bearer $TOKEN" -H 'content-type: application/fhir+json' "$API/fhir/R4/Patient" -d '{"resourceType":"Patient","name":[{"family":"SandboxFhirOther","given":["Gil"]}],"birthDate":"1972-01-02","maritalStatus":{"text":"Married"}}'
```

```text
{"issue":[{"code":"not-supported","diagnostics":"this server cannot store these Patient elements: maritalStatus","severity":"error"}],"resourceType":"OperationOutcome"}
```

## Step 7: FHIR is not a way round access control

You created Fern, but you are not on her care team. FHIR goes through the same checks and audit as `/api`, so her
allergies are refused, and the refusal says it is not an answer about allergies:

```sh
curl -s -H "authorization: Bearer $TOKEN" "$API/fhir/R4/AllergyIntolerance?patient=$FERN"
```

```text
{"issue":[{"code":"forbidden","diagnostics":"forbidden. This does not mean the patient has no allergies.","severity":"error"}],"resourceType":"OperationOutcome"}
```

## What this did not show

- **Conformance.** The resources were not checked against the FHIR validator or any profile here (UK Core, US Core);
  the service's tests check each one against the typed R4 model, and `scripts/gates/fhir-validator.sh` runs the
  HL7 validator on samples ([interoperability](../../../spec/interoperability/index.md)).
- **R5.** The R5 interface is read-only. See `/fhir/R5/metadata` for its resources and search parameters.
- **The audit trail as FHIR.** `/fhir/R4/AuditEvent` is for the auditor role; [tutorial 3](../03-a-duplicate-and-a-merge/index.md)
  reads the trail through `/api`.
- **Paging.** A long search answers a page and a `next` link (`_count` sets the page size).

Stop the stack when you are done: `sh scripts/try-it.sh down`.
