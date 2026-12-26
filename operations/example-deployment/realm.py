#!/usr/bin/env python3
"""Make the example's sign-in realm from the development one, so that the roles are written down once.

    python3 realm.py <development realm> <public address of the record> > realm.json

What differs from development: no client that takes a password without a browser, only the record's own address may be
returned to, a second factor for everybody, a long password, sessions that end, and a log of sign-ins.
"""
import json
import sys


# As long as a session may last: after it, a token would no longer say what the person did.
SESSION = 36000


def execution(priority, requirement, authenticator=None, flow=None, says=None):
    made = {"requirement": requirement, "priority": priority, "userSetupAllowed": False}
    if says:
        made["authenticatorConfig"] = says
    if flow:
        made.update({"flowAlias": flow, "authenticatorFlow": True})
    else:
        made.update({"authenticator": authenticator, "authenticatorFlow": False})
    return made


def flow(alias, description, top, executions):
    return {
        "alias": alias,
        "description": description,
        "providerId": "basic-flow",
        "topLevel": top,
        "builtIn": False,
        "authenticationExecutions": executions,
    }


def main():
    source, record = sys.argv[1], sys.argv[2]
    with open(source, encoding="utf-8") as f:
        realm = json.load(f)
    realm["displayName"] = "Electronic Health Record (example, not for clinical use)"
    realm["sslRequired"] = "all"
    realm["roles"]["realm"] = [r for r in realm["roles"]["realm"] if not r["name"].startswith("org-")]
    realm["clients"] = [c for c in realm["clients"] if not c.get("directAccessGrantsEnabled")]
    for client in realm["clients"]:
        if client["clientId"] == "ehr-web":
            client["description"] = "The browser UI (authorization code flow with PKCE)."
            client["redirectUris"] = [record + "/*"]
            client["webOrigins"] = [record]
            client["attributes"]["post.logout.redirect.uris"] = record + "/*"
            client["protocolMappers"].append(
                {
                    "name": "how-they-signed-in",
                    "protocol": "openid-connect",
                    "protocolMapper": "oidc-amr-mapper",
                    "config": {"access.token.claim": "true", "id.token.claim": "true"},
                }
            )
    realm.update(
        {
            "passwordPolicy": "length(14) and notUsername and notEmail and passwordHistory(5)",
            "permanentLockout": False,
            "failureFactor": 10,
            "ssoSessionIdleTimeout": 1800,
            "ssoSessionMaxLifespan": SESSION,
            "revokeRefreshToken": True,
            "refreshTokenMaxReuse": 0,
            "eventsEnabled": True,
            "eventsExpiration": 7776000,
            "adminEventsEnabled": True,
            "adminEventsDetailsEnabled": True,
            "otpPolicyType": "totp",
            "otpPolicyAlgorithm": "HmacSHA1",
            "otpPolicyDigits": 6,
            "otpPolicyPeriod": 30,
            "browserFlow": "browser with a second factor",
            "authenticationFlows": [
                flow(
                    "browser with a second factor",
                    "The sign-in cookie, or a password and then a code. The code is never optional.",
                    True,
                    [
                        execution(10, "ALTERNATIVE", "auth-cookie"),
                        execution(20, "ALTERNATIVE", flow="password and code"),
                    ],
                ),
                flow(
                    "password and code",
                    "A password, then a code from the person's own device.",
                    False,
                    [
                        execution(10, "REQUIRED", "auth-username-password-form", says="pwd"),
                        execution(20, "REQUIRED", "auth-otp-form", says="otp"),
                    ],
                ),
            ],
            # What each step puts in the token's `amr` (RFC 8176), which the API reads (EHR_SECOND_FACTOR).
            "authenticatorConfig": [
                {"alias": word, "config": {"default.reference.value": word, "default.reference.maxAge": str(SESSION)}}
                for word in ("pwd", "otp")
            ],
        }
    )
    json.dump(realm, sys.stdout, indent=2)
    print()


if __name__ == "__main__":
    main()
