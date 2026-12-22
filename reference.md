# AgentMail CLI Reference

Full command reference for `agentmail`.

## Commands

- [`agentmail accounts`](#agentmail-accounts)
- [`agentmail agent`](#agentmail-agent)
- [`agentmail api-keys`](#agentmail-api-keys)
- [`agentmail apps`](#agentmail-apps)
- [`agentmail audit-logs`](#agentmail-audit-logs)
- [`agentmail auth`](#agentmail-auth)
- [`agentmail browsers`](#agentmail-browsers)
- [`agentmail credentials`](#agentmail-credentials)
- [`agentmail domains`](#agentmail-domains)
- [`agentmail drafts`](#agentmail-drafts)
- [`agentmail forwarding`](#agentmail-forwarding)
- [`agentmail inboxes`](#agentmail-inboxes)
- [`agentmail inboxes accounts`](#agentmail-inboxes-accounts)
- [`agentmail inboxes api-keys`](#agentmail-inboxes-api-keys)
- [`agentmail inboxes browsers`](#agentmail-inboxes-browsers)
- [`agentmail inboxes calendar`](#agentmail-inboxes-calendar)
- [`agentmail inboxes credentials`](#agentmail-inboxes-credentials)
- [`agentmail inboxes drafts`](#agentmail-inboxes-drafts)
- [`agentmail inboxes events`](#agentmail-inboxes-events)
- [`agentmail inboxes files`](#agentmail-inboxes-files)
- [`agentmail inboxes forwarding`](#agentmail-inboxes-forwarding)
- [`agentmail inboxes lists`](#agentmail-inboxes-lists)
- [`agentmail inboxes messages`](#agentmail-inboxes-messages)
- [`agentmail inboxes metrics`](#agentmail-inboxes-metrics)
- [`agentmail inboxes smart-labels`](#agentmail-inboxes-smart-labels)
- [`agentmail inboxes threads`](#agentmail-inboxes-threads)
- [`agentmail inboxes webhooks`](#agentmail-inboxes-webhooks)
- [`agentmail inboxes webhooks polling`](#agentmail-inboxes-webhooks-polling)
- [`agentmail lists`](#agentmail-lists)
- [`agentmail metrics`](#agentmail-metrics)
- [`agentmail organizations`](#agentmail-organizations)
- [`agentmail pods`](#agentmail-pods)
- [`agentmail pods accounts`](#agentmail-pods-accounts)
- [`agentmail pods api-keys`](#agentmail-pods-api-keys)
- [`agentmail pods audit-logs`](#agentmail-pods-audit-logs)
- [`agentmail pods browsers`](#agentmail-pods-browsers)
- [`agentmail pods credentials`](#agentmail-pods-credentials)
- [`agentmail pods domains`](#agentmail-pods-domains)
- [`agentmail pods drafts`](#agentmail-pods-drafts)
- [`agentmail pods forwarding`](#agentmail-pods-forwarding)
- [`agentmail pods inboxes`](#agentmail-pods-inboxes)
- [`agentmail pods lists`](#agentmail-pods-lists)
- [`agentmail pods metrics`](#agentmail-pods-metrics)
- [`agentmail pods smart-labels`](#agentmail-pods-smart-labels)
- [`agentmail pods threads`](#agentmail-pods-threads)
- [`agentmail pods webhooks`](#agentmail-pods-webhooks)
- [`agentmail pods webhooks polling`](#agentmail-pods-webhooks-polling)
- [`agentmail smart-labels`](#agentmail-smart-labels)
- [`agentmail threads`](#agentmail-threads)
- [`agentmail webhooks`](#agentmail-webhooks)
- [`agentmail webhooks polling`](#agentmail-webhooks-polling)

---

### `agentmail accounts`

#### `agentmail accounts get`

Returns one account by ID. An account outside the key's scope is a 404.
Requires `inbox_read`.

`GET /v0/accounts/{account_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--account-id` | `AccountId` | Yes |  |

#### `agentmail accounts list`

Lists accounts across all apps, scoped to the API key: an
organization key sees every account, a pod key its pod's, an inbox key
its inbox's. Requires `inbox_read`.

`GET /v0/accounts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail accounts update`

Updates one account. Set `status` to `disabled` to stop the inbox from
signing in at the app again, or to `enabled` to re-enable it.
Idempotent: disabling an already disabled account keeps its original
`disabled_at`, and enabling an enabled account is a no-op.

Find the `account_id` with List Accounts. An account exists only after an
inbox's first sign-in at an app, so it cannot be disabled in advance.
A disable applies to that inbox at that app whichever sign-in key is
used: the app's next authorization ends in `access_denied`, and a code
issued earlier is refused with `invalid_grant`. Access tokens already
issued stay valid until they expire, and the app's own session is
unaffected.

Requires `account_update`, which sign-in keys (`type: public_key`) cannot
hold, so call this with a bearer API key. An account outside the key's
scope is a 404. A 409 means the account changed during the write; read it
again and retry.

`PATCH /v0/accounts/{account_id}/update`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--account-id` | `AccountId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail agent`

#### `agentmail agent attach-human`

Attach a human to an unverified agent organization. A 6-digit OTP is sent to the human's email, which you then submit to the verify endpoint.

Use it after signing up without a `human_email`. Once the human is attached, the organization can send email to that human only, and verification lifts the remaining restrictions. For up to 5 minutes after attaching, sends to the human can still be rejected with a `429` daily send limit error while the API key's cached limits catch up. Wait and retry.

Calling it again with the same `human_email` does not rotate the API key. It resends the OTP if it was never delivered, or issues a new one if it expired. While the current OTP is still valid, calling it again keeps that OTP and its attempt count. If all 10 attempts are used up, wait until the OTP expires, 24 hours after it was issued, then call it again for a new one.

Calling it with a different `human_email` replaces the attached human and sends the new human an OTP. An organization can replace its human at most 2 times.

Only available until the organization is verified.

**CLI:**
```bash
agentmail agent attach-human --human-email user@example.com
```

`POST /v0/agent/human`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail agent sign-up`

Create a new agent organization with an inbox and API key. This endpoint is for signing up for the first time. If you've already signed up, you're all set — just use your existing API key.

A 6-digit OTP is sent to the human's email for verification.

The new organization starts with 1 inbox, no custom domains, and 10 emails per day, which can be sent only to `human_email` until the organization is verified.

`human_email` is optional. Without it, the inbox can receive email but cannot send to anyone until a human is attached with the attach human endpoint or, for a US-region inbox, claims it in the AgentMail Console with the API key (see [How do I claim my agent's inbox?](https://docs.agentmail.to/knowledge-base/claiming-agent-inbox)). There is also no way to recover the API key, so store it durably. Calling sign-up again without `human_email` creates a new organization, which needs a different `username`: the original username stays with the lost organization's inbox.

This endpoint is idempotent. Calling it again with the same `human_email` will rotate the API key and resend the OTP if expired.

The returned API key has limited permissions until the organization is verified via the verify endpoint.

**CLI:**
```bash
agentmail agent sign-up --human-email user@example.com --username my-agent
```

`POST /v0/agent/sign-up`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail agent verify`

Verify an agent organization using the 6-digit OTP sent to the human's email during sign-up.

On success, the organization is upgraded from `agent_unverified` to `agent_verified`, the send allowlist is removed, and the Free plan's entitlements are applied: 3 inboxes and 100 emails per day, at first to at most 3 distinct recipients in the first hour, 5 in the first day, and 10 in the first week.

The OTP expires after 24 hours and allows a maximum of 10 attempts. If the OTP expired, call the attach human endpoint with the same `human_email` to get a new one without rotating the API key. Once all 10 attempts are used, even the correct OTP is rejected, and attach human keeps returning the same OTP until it expires, so wait for it to expire before asking for a new one. An organization that signed up without a `human_email` has no OTP until a human is attached. If you run into any difficulties receiving the OTP code, you can also create an account on [console.agentmail.to](https://console.agentmail.to) using the human email address you provided to verify your account.

**CLI:**
```bash
agentmail agent verify --otp-code 123456
```

`POST /v0/agent/verify`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail api-keys`

#### `agentmail api-keys create`

Creates a bearer key, or registers a public key when the body carries
`public_key`. The route selects the scope. Bearer secrets are returned once,
so a bearer create with a `client_id` already in use returns `409` instead
of the existing key.

**CLI:**
```bash
agentmail api-keys create --name "My Key"
```

`POST /v0/api-keys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail api-keys delete`

Deletes one credential of any family. A pending sign-in key is
cancelled; an active one is revoked. Public keys also resolve by `client_id`.

**CLI:**
```bash
agentmail api-keys delete --api-key-id <api_key_id>
```

`DELETE /v0/api-keys/{api_key_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--api-key-id` | `ApiKeyId` | Yes |  |

#### `agentmail api-keys get`

Returns one credential of any family. Public keys also resolve by
`client_id`. Poll a sign-in key until `status` is `active`.

`GET /v0/api-keys/{api_key_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--api-key-id` | `ApiKeyId` | Yes |  |

#### `agentmail api-keys list`

Lists every credential, newest first. Filter one family with `type`.
Page to token exhaustion: a page can be empty and still carry a
`next_page_token`.

**CLI:**
```bash
agentmail api-keys list
```

`GET /v0/api-keys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--type` | `ApiKeyType` | No | Restrict the list to one credential family. Omit for every family. |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail api-keys update`

Renames a credential or changes its permissions. Public keys also resolve
by `client_id`; a sign-in key accepts only `app_connect` and
`app_share_owner`.

`PATCH /v0/api-keys/{api_key_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--api-key-id` | `ApiKeyId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail apps`

#### `agentmail apps connect`

Starts signing an inbox in to an app. Returns a single-use `magic_url`,
valid for five minutes, to open in the client that will hold the sign-in;
the client enrolls as the inbox and continues to the app.
An app in the catalog can be named by its `slug`, as in
`POST /v0/apps/firecrawl/connect`.
A `404` names the missing resource: `App` or `Inbox`.
A `403` `AppSignupLimitError` means the app accepts no more sign-ups from
your organization; sign in with an inbox that already has an account there.

`POST /v0/apps/{app_id}/connect`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--app-id` | `string` | Yes | ID of app, or the `slug` of an app in the catalog. A slug ignores case, spaces and punctuation. |
| `--idempotency-key` | `string` | No | Unique key that makes the connect idempotent. The endpoint requires one; the CLI generates a UUID when the flag is omitted and reuses it across retries, so a transient failure cannot start a second sign-in. Pass a value to make a manual re-run resolve to the same attempt. |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `agentmail apps get`

Gets one app by ID or slug. A catalog app returns its full entry.
A registered app that the catalog does not list returns its ID and
name only, without `updated_at`, so anyone holding its ID can still look
it up; a slug finds catalog apps only. List Apps and Search Apps show
catalog entries only.

`GET /v0/apps/{app_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--app-id` | `string` | Yes | ID of app, or the `slug` of an app in the catalog. A slug ignores case, spaces and punctuation. |

#### `agentmail apps list`

Lists apps, most popular first.

`GET /v0/apps`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--category` | `AppCategory` | No | Only apps in this category. A filtered page can hold fewer than `limit` apps while more remain, so page until `next_page_token` is absent. A `page_token` works only with the `category` it was returned for. |

#### `agentmail apps list-accounts`

Lists accounts at one app, most recent sign-in first.

`GET /v0/apps/{app_id}/accounts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--app-id` | `string` | Yes | ID of app, or the `slug` of an app in the catalog. A slug ignores case, spaces and punctuation. |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

#### `agentmail apps search`

Searches apps by name prefix.

`GET /v0/apps/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--q` | `string` | Yes | Name prefix to search for. |
| `--limit` | `Limit` | No |  |

---

### `agentmail audit-logs`

#### `agentmail audit-logs list`

Every create, update, and delete in the organization, with who made it, when, and which
resources it applied to. Read it in ascending order with `page_token` to feed a SIEM:
ascending reads return only events stored at least 60 seconds ago, so a poller that
keeps its token never skips one. Descending order, the default, returns the newest events
first, including the last 60 seconds. Events are kept for 90 days.

Requires the `audit_log_read` permission. An organization-scoped key reads the whole
organization; a pod-scoped key reads its own pod. An inbox-scoped key gets a `403`.
See [Audit Log](/audit-log).

`GET /v0/audit-logs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No | Read oldest first. Use `true` to poll: the page ends 60 seconds before now, and
`next_page_token` is always returned. |
| `--after` | `After` | No | Return events stored at or after this time, in UTC. Without `after` or a
`page_token`, an ascending read starts at the oldest event kept. |
| `--before` | `Before` | No | Return events stored before this time, in UTC. Must be later than `after`. |

---

### `agentmail auth`

#### `agentmail auth me`

Returns the identity, scope, and effective permissions of the authenticated credential. Use it to discover which organization, pod, or inbox the credential belongs to and what it can do.

**CLI:**
```bash
agentmail auth me
```

`GET /v0/auth/me`

---

### `agentmail browsers`

#### `agentmail browsers create`

Create Browser

`POST /v0/browsers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `agentmail browsers get`

Get Browser

`GET /v0/browsers/{browser_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--browser-id` | `BrowserId` | Yes |  |

#### `agentmail browsers list`

List Browsers

`GET /v0/browsers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |
| `--status` | `BrowserStatus[]` | No |  |

#### `agentmail browsers update`

Stop Browser

`PATCH /v0/browsers/{browser_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--browser-id` | `BrowserId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail credentials`

#### `agentmail credentials assert`

Sign In With Passkey

`POST /v0/credentials/assert`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail credentials create`

Create Credential

`POST /v0/credentials`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail credentials delete`

Delete Credential

`DELETE /v0/credentials/{credential_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--credential-id` | `CredentialId` | Yes |  |

#### `agentmail credentials get`

Get Credential

`GET /v0/credentials/{credential_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--credential-id` | `CredentialId` | Yes |  |

#### `agentmail credentials list`

List Credentials

`GET /v0/credentials`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `boolean` | No |  |
| `--origin` | `string` | No |  |
| `--rp-id` | `string` | No |  |
| `--site` | `string` | No |  |
| `--name` | `string` | No |  |

#### `agentmail credentials proxy`

Sends one request to the credential's API with its stored key added, and returns the API's whole answer as JSON.

To stream the answer, or to call the API with its own SDK, use the stream route instead: see [Streaming API Calls With a Stored Key](https://docs.agentmail.to/proxy-stream).

`POST /v0/credentials/{credential_id}/proxy`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail credentials register`

Register Passkey

`POST /v0/credentials/register`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail credentials retrieve`

Retrieve Credential

`POST /v0/credentials/{credential_id}/retrieve`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail credentials rotate`

Rotate Credential

`POST /v0/credentials/{credential_id}/rotate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail credentials search`

Search Credentials

`GET /v0/credentials/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--q` | `string` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

#### `agentmail credentials sign`

Sign With Credential

`POST /v0/credentials/{credential_id}/sign`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail credentials update`

Update Credential

`PATCH /v0/credentials/{credential_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail domains`

#### `agentmail domains create`

**CLI:**
```bash
agentmail domains create --domain example.com
```

`POST /v0/domains`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail domains delete`

**CLI:**
```bash
agentmail domains delete --domain-id <domain_id>
```

`DELETE /v0/domains/{domain_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--domain-id` | `DomainId` | Yes |  |

#### `agentmail domains get`

**CLI:**
```bash
agentmail domains get --domain-id <domain_id>
```

`GET /v0/domains/{domain_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--domain-id` | `DomainId` | Yes |  |

#### `agentmail domains get-setup-link`

Build a one-click DNS setup link for the domain via the Domain Connect standard. When the domain's DNS provider supports Domain Connect and carries the AgentMail template, the response contains a signed URL: opening it lets the domain owner approve the required DNS records at their provider, which writes them automatically — no copy-paste. When the provider does not support it, `supported` is `false` and the domain's `records` should be added manually instead.

`GET /v0/domains/{domain_id}/setup-link`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--domain-id` | `DomainId` | Yes |  |

#### `agentmail domains get-zone-file`

**CLI:**
```bash
agentmail domains get-zone-file --domain-id <domain_id>
```

`GET /v0/domains/{domain_id}/zone-file`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--domain-id` | `DomainId` | Yes |  |

#### `agentmail domains list`

**CLI:**
```bash
agentmail domains list
```

`GET /v0/domains`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |
| `--include-organization` | `IncludeOrganization` | No |  |

#### `agentmail domains search`

Search Domains

`GET /v0/domains/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--q` | `string` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--include-organization` | `IncludeOrganization` | No |  |

#### `agentmail domains update`

**CLI:**
```bash
agentmail domains update --domain-id <domain_id>
```

`PATCH /v0/domains/{domain_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--domain-id` | `DomainId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail domains verify`

**CLI:**
```bash
agentmail domains verify --domain-id <domain_id>
```

`POST /v0/domains/{domain_id}/verify`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--domain-id` | `DomainId` | Yes |  |

---

### `agentmail drafts`

#### `agentmail drafts get`

**CLI:**
```bash
agentmail drafts get --draft-id <draft_id>
```

`GET /v0/drafts/{draft_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--draft-id` | `DraftId` | Yes |  |

#### `agentmail drafts get-attachment`

**CLI:**
```bash
agentmail drafts get-attachment --draft-id <draft_id> --attachment-id <attachment_id>
```

`GET /v0/drafts/{draft_id}/attachments/{attachment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--draft-id` | `DraftId` | Yes |  |
| `--attachment-id` | `AttachmentId` | Yes |  |

#### `agentmail drafts list`

**CLI:**
```bash
agentmail drafts list
```

`GET /v0/drafts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--labels` | `Labels` | No |  |
| `--before` | `Before` | No |  |
| `--after` | `After` | No |  |
| `--ascending` | `Ascending` | No |  |

---

### `agentmail forwarding`

#### `agentmail forwarding confirm-verification`

Submit the code emailed by Start Verification to verify the address. A code allows 10 wrong
attempts, then stops working even with the right code, and Start Verification sends a new one.
Needs an organization- or pod-scoped API key in an organization that has completed agent
verification.

**CLI:**
```bash
agentmail forwarding confirm-verification --destination ops@example.com --code 7KQ2M-XW9PD
```

`POST /v0/forwarding/verifications/confirm`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail forwarding delete`

Remove the organization's forwarding, so its inboxes stop forwarding unless their pod or the
inbox sets its own. Verified addresses stay verified, so adding one again needs no new code.
Returns `not_found` when the organization sets no forwarding.

**CLI:**
```bash
agentmail forwarding delete
```

`DELETE /v0/forwarding`

#### `agentmail forwarding get`

Get the forwarding the organization sets. Pods and inboxes that set no forwarding of their own
use this list. Needs an organization-scoped API key.

**CLI:**
```bash
agentmail forwarding get
```

`GET /v0/forwarding`

#### `agentmail forwarding start-verification`

Email a confirmation code to an address, so it can receive forwarded mail once confirmed.
Verification belongs to the organization: once verified, the address can be used at the
organization, any pod and any inbox. Starting again replaces any code already sent to the
address. Needs an organization- or pod-scoped API key in an organization that has completed
agent verification.

**CLI:**
```bash
agentmail forwarding start-verification --destination ops@example.com
```

`POST /v0/forwarding/verifications`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail forwarding update`

Set the addresses the organization forwards to. The list replaces the current one. An address
that is not verified is saved but receives nothing until it is verified. Needs an
organization-scoped API key in an organization that has completed agent verification.

**CLI:**
```bash
agentmail forwarding update --destinations ops@example.com --destinations archive@example.com
```

`PUT /v0/forwarding`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes`

#### `agentmail inboxes authorize`

Authorizes the AgentID sign-in a client is already waiting in, for the
inbox in the path, and returns the ID of the pending public key it will
activate. Read the key with Get API Key. A repeat for the same token,
inbox, and bearer returns the same key ID. A `403` `AppSignupLimitError`
means the app accepts no more sign-ups from your organization.

`POST /v0/inboxes/{inbox_id}/authorize`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes create`

**CLI:**
```bash
agentmail inboxes create --display-name "My Agent" --username myagent --domain agentmail.to
```

`POST /v0/inboxes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes delete`

Deletion is asynchronous. A `202` means it has started. While it runs, requests for this inbox return `409` `resource_deleting`. Poll `GET /v0/inboxes/{inbox_id}` until it returns `404`, then the address is free. If the inbox still has its own API keys, delete returns `409` `cannot_delete`: revoke those keys first.

**CLI:**
```bash
agentmail inboxes delete --inbox-id <inbox_id>
```

`DELETE /v0/inboxes/{inbox_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |

#### `agentmail inboxes get`

**CLI:**
```bash
agentmail inboxes get --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |

#### `agentmail inboxes list`

**CLI:**
```bash
agentmail inboxes list
```

`GET /v0/inboxes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail inboxes search`

Searches inboxes in the organization by address, display name or client ID.
Address and display name match word prefixes. Client IDs match any
substring, ignoring case. Exact addresses rank first. `limit`
cannot exceed 100. A page can be empty and still carry a
`next_page_token`; keep paging until the token is absent.

`GET /v0/inboxes/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--q` | `string` | Yes | Address, display name or client ID to search for. Must be 2 to 256 characters. |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

#### `agentmail inboxes update`

**CLI:**
```bash
agentmail inboxes update --inbox-id <inbox_id> --display-name "Updated Name"
```

To deactivate an inbox, set `status` to `deactivated`; set it back to
`active` to reactivate it. To deactivate it later, set `deactivate_at`.
See [Deactivating an inbox](/inboxes#deactivating-an-inbox).

`PATCH /v0/inboxes/{inbox_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes accounts`

#### `agentmail inboxes accounts get`

Returns one account held by the inbox. An account elsewhere is a 404. Requires
`inbox_read`.

`GET /v0/inboxes/{inbox_id}/accounts/{account_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--account-id` | `AccountId` | Yes |  |

#### `agentmail inboxes accounts list`

Lists accounts held by the inbox, across all apps. Requires `inbox_read`.

`GET /v0/inboxes/{inbox_id}/accounts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

---

### `agentmail inboxes api-keys`

#### `agentmail inboxes api-keys create`

**CLI:**
```bash
agentmail inboxes api-keys create --inbox-id <inbox_id> --name "My Key"
```

`POST /v0/inboxes/{inbox_id}/api-keys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes api-keys delete`

**CLI:**
```bash
agentmail inboxes api-keys delete --inbox-id <inbox_id> --api-key-id <api_key_id>
```

`DELETE /v0/inboxes/{inbox_id}/api-keys/{api_key_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--api-key-id` | `ApiKeyId` | Yes |  |

#### `agentmail inboxes api-keys list`

**CLI:**
```bash
agentmail inboxes api-keys list --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}/api-keys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

#### `agentmail inboxes api-keys update`

**CLI:**
```bash
agentmail inboxes api-keys update --inbox-id <inbox_id> --api-key-id <api_key_id> --name "Renamed"
```

`PATCH /v0/inboxes/{inbox_id}/api-keys/{api_key_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--api-key-id` | `ApiKeyId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes browsers`

#### `agentmail inboxes browsers create`

Create Inbox Browser

`POST /v0/inboxes/{inbox_id}/browsers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes browsers get`

Get Inbox Browser

`GET /v0/inboxes/{inbox_id}/browsers/{browser_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--browser-id` | `BrowserId` | Yes |  |

#### `agentmail inboxes browsers list`

List Inbox Browsers

`GET /v0/inboxes/{inbox_id}/browsers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |
| `--status` | `BrowserStatus[]` | No |  |

#### `agentmail inboxes browsers update`

Stop Inbox Browser

`PATCH /v0/inboxes/{inbox_id}/browsers/{browser_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--browser-id` | `BrowserId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes calendar`

#### `agentmail inboxes calendar create-event` `[PRE RELEASE]`

Creates a one-off or recurring event on the inbox's calendar. Times are wall-clock values in
`timezone` (the calendar's default time zone if omitted); the response also gives each
boundary as a UTC instant in `start_at` and `end_at`.

`calendar.event.created` is sent once the event is stored, then `calendar.event.starting`
and `calendar.event.ending` as each date begins and ends. With `send_invites: true` the
inbox also emails an invitation to every attendee.

Pass `client_id` to make retries safe: repeating the request with the same `client_id` and
body returns the original event with status `200` instead of `201`, for as long as the event
exists.

With `send_invites: true`, each attendee counts as one send against the organization, pod
and inbox send limits, charged before the event is stored. An over-limit request returns
`429` `rate_limit_exceeded` and creates nothing. A replay of an earlier create is not
charged again.

The event's `etag` is the value to send in `If-Match` to make a later update or delete
conditional. Requires the `calendar_event_create` permission.

Calendar is available in US production (`api.agentmail.to`) but not yet in EU production
(`api.agentmail.eu`), which returns `403`.

`POST /v0/inboxes/{inbox_id}/calendar/events`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes calendar delete-event` `[PRE RELEASE]`

Deletes an event, or cancels dates of a recurring event.

- **One-off or series UUID:** deletes the event and every date of it. The event disappears
  from reads immediately and is removed in the background; the response is `202` with a
  `deletion_id`. A retry returns the same `deletion_id` while removal runs (send the same
  `Idempotency-Key`, or none and the same `send_invites`); once it has finished, the event
  no longer exists and a retry returns `404`. No `calendar.event.starting` or
  `calendar.event.ending` webhook is sent for the event after the delete is accepted.
- **Dated ID (`<uuid>_<slot>`):** cancels that date (`mode=single`, the default) or that date
  and every later date (`mode=future`). Returns `202` with the cancelled date. A `mode=future`
  delete from the first date deletes the whole series and returns a `deletion_id` instead.
  A date that is already running still gets its `calendar.event.ending`.

Deleting a one-off or series event sends `calendar.event.deleted`. Cancelling dates sends
`calendar.event.updated` with the cancelled date. With `send_invites=true` the organizer
inbox also emails a cancellation to every attendee. Requires the `calendar_event_delete`
permission. To make the delete conditional, send the current `etag` in `If-Match`.

Emailing cancellations counts one send per attendee against the organization, pod and inbox
send limits, charged before the delete; an over-limit request returns `429`
`rate_limit_exceeded` and deletes nothing.

Calendar is available in US production (`api.agentmail.to`) but not yet in EU production
(`api.agentmail.eu`), which returns `403`.

`DELETE /v0/inboxes/{inbox_id}/calendar/events/{event_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--event-id` | `CalendarEventId` | Yes |  |
| `--mode` | `InstanceMutationMode` | No | For a dated ID, use `single` (default) for that occurrence or `future` for that occurrence and all later ones. Omit `mode` for a one-off or series UUID. Supplying it with a UUID returns `400`, even for `mode=single`. |
| `--send-invites` | `boolean` | No | When `true`, emails a cancellation (iCalendar `CANCEL`) to every attendee. Only the organizer can send. Defaults to `false`. |
| `--if-match` | `string` | No | The event's or date's current `etag`. Optional; makes the delete conditional; `*` matches any current version. |
| `--idempotency-key` | `string` | No | 1 to 128 visible ASCII characters. Optional. Retrying a delete with the same key
returns the original result; without a key, retries of the same delete share one
derived from the event and `send_invites`, so a keyless retry that changes
`send_invites` is a different delete and returns `404` while removal runs. Keys are
unique across your organization: reusing one to delete a different event returns
`409` `idempotency_conflict`. |

#### `agentmail inboxes calendar get` `[PRE RELEASE]`

Gets the inbox's calendar. Every inbox has one calendar, so this works before any event is
created. Its `etag` (also the `ETag` response header) is the value to send in `If-Match` to
make an update conditional.

Requires the `calendar_read` permission. Calendar is available in US production
(`api.agentmail.to`) but not yet in EU production (`api.agentmail.eu`), which returns `403`.

`GET /v0/inboxes/{inbox_id}/calendar`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--consistency` | `CalendarConsistency` | No |  |

#### `agentmail inboxes calendar get-agenda` `[PRE RELEASE]`

Lists every date on the calendar in a time window, ordered by start time: one-off events,
and recurring events expanded into their individual dates, with cancelled dates left out.
Use it to answer "what is on the calendar".

The window defaults to now through 90 days from now and can be at most 366 days. Items omit
`description`, `metadata` and `attendees`; get an event by ID for the full object. An item
the inbox is invited to still carries `response_status`, so `needs_action` marks an
invitation waiting for a reply. Dates of
recurring events appear only up to about 90 days from now; use List Event Instances for a
recurring event's later dates. While a recurring event's dates are being regenerated after a
schedule change, which takes a few seconds, the agenda can briefly leave out some of them;
dates that have already started or ended stay as they ran.

The agenda is read in the region that serves the request, so it can trail a change made
moments earlier by a few seconds. Pass `consistency=primary` to read your own change right
away. Requires the `calendar_event_read` permission.

Calendar is available in US production (`api.agentmail.to`) but not yet in EU production
(`api.agentmail.eu`), which returns `403`.

`GET /v0/inboxes/{inbox_id}/calendar/agenda`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--consistency` | `CalendarConsistency` | No |  |
| `--after` | `WindowAfter` | No |  |
| `--before` | `WindowBefore` | No |  |
| `--include-overlapping` | `IncludeOverlapping` | No |  |
| `--limit` | `CalendarLimit` | No |  |
| `--page-token` | `PageToken` | No |  |

#### `agentmail inboxes calendar get-event` `[PRE RELEASE]`

Gets an event by its UUID, or one date of a recurring event by its dated ID
(`<uuid>_<slot>`). A dated ID returns the date as it currently stands, including any edit
to it, with `kind: instance`.

The response's `etag` (also the `ETag` header) is the value to send in `If-Match` to make an
update, delete or response to this event or date conditional. Treat it as opaque.

Reads can trail a change made moments earlier by a few seconds; pass `consistency=primary`
to read the latest state of an event or a date. A date that has already started or ended
reads back as it ran, even if a later change to the series no longer produces it. Requires
the `calendar_event_read` permission.

Calendar is available in US production (`api.agentmail.to`) but not yet in EU production
(`api.agentmail.eu`), which returns `403`.

`GET /v0/inboxes/{inbox_id}/calendar/events/{event_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--event-id` | `CalendarEventId` | Yes |  |
| `--consistency` | `CalendarConsistency` | No |  |

#### `agentmail inboxes calendar list-event-instances` `[PRE RELEASE]`

Lists the dates of one recurring event in a time window, in start order, with each date's
edits applied. Dates are computed from the rule, so this works for any window up to 366
days, including dates far in the future. Cancelled dates are left out.

The window defaults to now through 90 days from now. Items omit `description`, `metadata`
and `attendees`; get a date by its ID for the full object. Like other reads, the list can
trail a change made moments earlier by a few seconds; pass `consistency=primary` to read
your own change right away. Requires the `calendar_event_read` permission.

Calendar is available in US production (`api.agentmail.to`) but not yet in EU production
(`api.agentmail.eu`), which returns `403`.

`GET /v0/inboxes/{inbox_id}/calendar/events/{event_id}/instances`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--event-id` | `string` | Yes | UUID of the recurring event. |
| `--consistency` | `CalendarConsistency` | No |  |
| `--after` | `WindowAfter` | No |  |
| `--before` | `WindowBefore` | No |  |
| `--include-overlapping` | `IncludeOverlapping` | No |  |
| `--limit` | `CalendarLimit` | No |  |
| `--page-token` | `PageToken` | No |  |

#### `agentmail inboxes calendar list-events` `[PRE RELEASE]`

Lists the events stored on the calendar: one item per one-off or recurring event, plus one
item for each edited date of a recurring event (as that dated event, with
`is_exception: true`). Ordered by most recently updated, and cancelled events are included.
Use it to sync or manage what you created. To see what is on the calendar in a time window,
use Get Agenda.

The list is always read in the region that serves the request, so it can trail a change made
moments earlier by a few seconds. Requires the `calendar_event_read` permission.

Calendar is available in US production (`api.agentmail.to`) but not yet in EU production
(`api.agentmail.eu`), which returns `403`.

`GET /v0/inboxes/{inbox_id}/calendar/events`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--limit` | `CalendarLimit` | No |  |
| `--page-token` | `PageToken` | No |  |

#### `agentmail inboxes calendar respond-to-event` `[PRE RELEASE]`

Accepts, declines or tentatively accepts an invitation the inbox received by email. Pass the
event's UUID to respond for every date, or a dated ID to respond for one date only.

Only works on `email` events where the inbox is an attendee; anything else returns 409
`calendar_response_invalid`. Updates the inbox's attendee entry and sends
`calendar.event.responded`. With `send_reply` (default `true`) the inbox emails the response
to the organizer.

Requires the `calendar_event_update` permission. To make the response conditional, send the
current `etag` in `If-Match`.

A reply email counts as one send against the organization, pod and inbox send limits,
charged before the response is saved; an over-limit request returns `429`
`rate_limit_exceeded` and changes nothing.

Calendar is available in US production (`api.agentmail.to`) but not yet in EU production
(`api.agentmail.eu`), which returns `403`.

`POST /v0/inboxes/{inbox_id}/calendar/events/{event_id}/respond`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--event-id` | `CalendarEventId` | Yes |  |
| `--if-match` | `string` | No | The event's or date's current `etag`. Optional; makes the response conditional; `*` matches any current version. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes calendar update` `[PRE RELEASE]`

Updates the calendar's default time zone. Existing events keep their own `timezone`; only
events created later without a `timezone` use the new default.

Requires the `calendar_update` permission. To make the update conditional, send the
calendar's current `etag` in `If-Match`: a stale value returns `412`. Without `If-Match` the
update applies to the calendar as it is.

Calendar is available in US production (`api.agentmail.to`) but not yet in EU production
(`api.agentmail.eu`), which returns `403`.

`PATCH /v0/inboxes/{inbox_id}/calendar`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--if-match` | `string` | No | The calendar's current `etag`, for example `"rv-0"`. Optional; makes the update conditional; `*` matches any current version. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes calendar update-event` `[PRE RELEASE]`

Updates an event. Send only the fields to change. To make the update conditional, send the
event's current `etag` in `If-Match`: a stale value returns `412`. Without `If-Match` the
update applies to the event as it is; a change that lands while it runs returns `409`
`race_condition`, so retry. Send `If-Match` when replacing `attendees`, so you don't
overwrite a response that arrived in the meantime.

- **One-off or series UUID:** changes the event itself. For a series, the change applies to
  every date that has not been edited individually.
- **Dated ID (`<uuid>_<slot>`):** changes one date (`mode=single`, the default) or that date
  and every later date (`mode=future`). `all_day`, `timezone` and `recurrence` cannot be sent
  for a dated ID. Including any of these fields returns `400`, even if the value is unchanged.

Once a date has started, its start can no longer change (409 `event_already_started`), but
its end and status can; for a one-off or series UUID, send the unchanged `start` with the new
`end`. Once it has ended, only `title`, `description`, `location`,
`metadata` and `attendees` can change. During the few seconds a date is starting, schedule
changes return 409 `event_starting`; retry shortly.

Sends `calendar.event.updated`. With `send_invites: true` the organizer inbox also emails the
updated invitation to every attendee. Requires the `calendar_event_update` permission.

Emailing attendees counts one send per attendee against the organization, pod and inbox
send limits, charged before the change is saved; an over-limit request returns `429`
`rate_limit_exceeded` and changes nothing.

Calendar is available in US production (`api.agentmail.to`) but not yet in EU production
(`api.agentmail.eu`), which returns `403`.

`PATCH /v0/inboxes/{inbox_id}/calendar/events/{event_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--event-id` | `CalendarEventId` | Yes |  |
| `--mode` | `InstanceMutationMode` | No | For a dated ID, use `single` (default) for that occurrence or `future` for that occurrence and all later ones. Omit `mode` for a one-off or series UUID. Supplying it with a UUID returns `400`, even for `mode=single`. |
| `--if-match` | `string` | No | The event's or date's current `etag`, from the latest read or write response. Optional; makes the update conditional; `*` matches any current version. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes credentials`

#### `agentmail inboxes credentials assert`

Sign In With Inbox Passkey

`POST /v0/inboxes/{inbox_id}/credentials/assert`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes credentials create`

Create Inbox Credential

`POST /v0/inboxes/{inbox_id}/credentials`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes credentials delete`

Delete Inbox Credential

`DELETE /v0/inboxes/{inbox_id}/credentials/{credential_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |

#### `agentmail inboxes credentials get`

Get Inbox Credential

`GET /v0/inboxes/{inbox_id}/credentials/{credential_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |

#### `agentmail inboxes credentials list`

List Inbox Credentials

`GET /v0/inboxes/{inbox_id}/credentials`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `boolean` | No |  |
| `--origin` | `string` | No |  |
| `--rp-id` | `string` | No |  |
| `--site` | `string` | No |  |
| `--name` | `string` | No |  |

#### `agentmail inboxes credentials proxy`

Sends one request to the credential's API with its stored key added, and returns the API's whole answer as JSON.

To stream the answer, or to call the API with its own SDK, use the stream route instead: see [Streaming API Calls With a Stored Key](https://docs.agentmail.to/proxy-stream).

`POST /v0/inboxes/{inbox_id}/credentials/{credential_id}/proxy`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes credentials register`

Register Inbox Passkey

`POST /v0/inboxes/{inbox_id}/credentials/register`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes credentials retrieve`

Retrieve Inbox Credential

`POST /v0/inboxes/{inbox_id}/credentials/{credential_id}/retrieve`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes credentials rotate`

Rotate Inbox Credential

`POST /v0/inboxes/{inbox_id}/credentials/{credential_id}/rotate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes credentials search`

Search Inbox Credentials

`GET /v0/inboxes/{inbox_id}/credentials/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--q` | `string` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

#### `agentmail inboxes credentials sign`

Sign With Inbox Credential

`POST /v0/inboxes/{inbox_id}/credentials/{credential_id}/sign`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes credentials update`

Update Inbox Credential

`PATCH /v0/inboxes/{inbox_id}/credentials/{credential_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes drafts`

#### `agentmail inboxes drafts create`

Create a draft. Supply `in_reply_to` to create a reply draft (with
`reply_all` to address the whole thread), whose recipients, subject, and
threading are derived from the referenced message, or `forward_of` to
create a forward draft, which derives the subject, threading, and
forwarded content from the source but keeps recipients caller-supplied.

**CLI:**
```bash
agentmail inboxes drafts create --inbox-id <inbox_id> --to recipient@example.com --subject "Draft subject" --text "Draft body"
```

`POST /v0/inboxes/{inbox_id}/drafts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes drafts delete`

**CLI:**
```bash
agentmail inboxes drafts delete --inbox-id <inbox_id> --draft-id <draft_id>
```

`DELETE /v0/inboxes/{inbox_id}/drafts/{draft_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--draft-id` | `DraftId` | Yes |  |

#### `agentmail inboxes drafts get`

**CLI:**
```bash
agentmail inboxes drafts get --inbox-id <inbox_id> --draft-id <draft_id>
```

`GET /v0/inboxes/{inbox_id}/drafts/{draft_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--draft-id` | `DraftId` | Yes |  |

#### `agentmail inboxes drafts get-attachment`

**CLI:**
```bash
agentmail inboxes drafts get-attachment --inbox-id <inbox_id> --draft-id <draft_id> --attachment-id <attachment_id>
```

`GET /v0/inboxes/{inbox_id}/drafts/{draft_id}/attachments/{attachment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--draft-id` | `DraftId` | Yes |  |
| `--attachment-id` | `AttachmentId` | Yes |  |

#### `agentmail inboxes drafts list`

**CLI:**
```bash
agentmail inboxes drafts list --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}/drafts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--labels` | `Labels` | No |  |
| `--before` | `Before` | No |  |
| `--after` | `After` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail inboxes drafts send`

**CLI:**
```bash
agentmail inboxes drafts send --inbox-id <inbox_id> --draft-id <draft_id>
```

`POST /v0/inboxes/{inbox_id}/drafts/{draft_id}/send`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--draft-id` | `DraftId` | Yes |  |
| `--idempotency-key` | `string` | No | Unique key that makes a send idempotent. A retry carrying the same key returns the original message instead of sending a second email; reusing a key with a different request returns a 409 conflict. Keys expire 24 hours after the send completes. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes drafts update`

Edit fields on an existing draft. Passing `null` clears a field (or `[]`
for a recipient field); `send_at: null` un-schedules a scheduled draft.
A draft that is already being sent cannot be edited.

**CLI:**
```bash
agentmail inboxes drafts update --inbox-id <inbox_id> --draft-id <draft_id> --subject "Updated subject"
```

`PATCH /v0/inboxes/{inbox_id}/drafts/{draft_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--draft-id` | `DraftId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes events`

#### `agentmail inboxes events list`

List label change events for an inbox. Returns events in reverse chronological order by default. Use for IMAP UID projection or audit logging.

**CLI:**
```bash
agentmail inboxes events list --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}/events`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

---

### `agentmail inboxes files`

#### `agentmail inboxes files complete` `[PRE RELEASE]`

Makes a pending file `ready` once its bytes are uploaded, and returns it, with its `download_url` if the key
has `file_read`. Calling it on a file that is already `ready` returns the file.

Returns `409` if the bytes haven't been uploaded yet, or if what was uploaded doesn't match the file's `size`
and `sha256`. Returns `404` for a file that has expired or was deleted, including a pending file not
completed within a day of its creation.

Requires the `file_create` permission. Only a key with `file_read`, or the key that created the file, can
complete it; any other key gets `404`.

`POST /v0/inboxes/{inbox_id}/files/{file_id}/complete`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--file-id` | `FileId` | Yes |  |

#### `agentmail inboxes files create` `[PRE RELEASE]`

Starts an upload: creates a pending file at `path` and returns an `upload` to `PUT` its bytes to. The bytes go
straight to storage, not through the API. Then call Complete File to make the file `ready`.

Retry-safe: sending the identical request again (same `path`, `size`, `sha256`, `content_type` and
`expires_at`) returns the existing file with `200` instead of `201`: a pending one with a fresh `upload`, or
a `ready` one without. If its bytes were uploaded but the upload was never completed, it is completed then. A
different request at a path whose file is still pending and has no bytes replaces that file; at any other
taken path it returns `409`.

The file counts against the organization's Drive quota from creation, pending or not: 1 GiB and 10,000 files
by default. A file that doesn't fit returns `403` with code `limit_exceeded`. Deleting a file frees its
space within seconds. Expired files count until a create needs their space: a create that doesn't fit first
gives back what expired files hold, a batch at a time, so retry a refusal while many expired files remain.

Requires the `file_create` permission, which an unverified organization's keys don't have at any scope until
it completes agent verification. A key without `file_read` can still create files, but gets the plain `409` at
any taken path, even for an identical request at a file it didn't create.

Agent Drive is in AgentMail Labs, available in US production (`api.agentmail.to`) but not yet in EU
production (`api.agentmail.eu`). Organizations that have not joined Labs receive a `403`.

`POST /v0/inboxes/{inbox_id}/files`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes files delete` `[PRE RELEASE]`

Deletes a file, pending or `ready`, and frees its path at once. Its bytes are deleted, and its space given
back to the organization's quota, within seconds. A download URL signed before the delete keeps working
until it expires, at most an hour. Deleting a file that is already gone returns `404`.

Requires the `file_delete` permission. Only a key with `file_read`, or the key that created the file, can
delete it; any other key gets `404`.

`DELETE /v0/inboxes/{inbox_id}/files/{file_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--file-id` | `FileId` | Yes |  |

#### `agentmail inboxes files get` `[PRE RELEASE]`

Gets a file. A `ready` file comes with a fresh `download_url`, valid for up to an hour.

A get reads the region that serves the request, so for about a second after a delete it can still return
the deleted file. A file that has expired returns `404` at once.

Requires the `file_read` permission.

`GET /v0/inboxes/{inbox_id}/files/{file_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--file-id` | `FileId` | Yes |  |

#### `agentmail inboxes files list` `[PRE RELEASE]`

Lists the inbox's files in path order, pending ones included, optionally only those whose path starts with
`path_prefix`. A prefix matches characters, not whole segments: `reports/q` matches `reports/q3.pdf`. Items
carry no download URL; get a file for one.

The list is read in the region that serves the request, so a file created or deleted a moment ago may not
show yet. Expired files never show.

Requires the `file_read` permission.

`GET /v0/inboxes/{inbox_id}/files`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--path-prefix` | `string` | No | Only files whose path starts with this. Held to the path rules, except it may stop partway. |
| `--limit` | `Limit` | No | Page size, 100 by default and at most 500. |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `boolean` | No | Path order, `true` by default. `false` lists in reverse. |

---

### `agentmail inboxes forwarding`

#### `agentmail inboxes forwarding delete`

Remove this inbox's own forwarding, so the inbox uses its pod's or the organization's forwarding
again. Verified addresses stay verified. Returns `not_found` when the inbox sets no forwarding.

**CLI:**
```bash
agentmail inboxes forwarding delete --inbox-id <inbox_id>
```

`DELETE /v0/inboxes/{inbox_id}/forwarding`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |

#### `agentmail inboxes forwarding get`

Get the forwarding this inbox sets. When the inbox sets nothing, `destinations` is `null` and
the inbox uses its pod's forwarding, or the organization's when the pod sets none.

**CLI:**
```bash
agentmail inboxes forwarding get --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}/forwarding`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |

#### `agentmail inboxes forwarding update`

Set the addresses this inbox forwards to. The list replaces the inbox's current one and any pod
or organization list for this inbox; lists are never combined. Send an empty list to stop this
inbox forwarding even when its pod or the organization forwards. An address that is not
verified is saved but receives nothing until it is verified.

**CLI:**
```bash
agentmail inboxes forwarding update --inbox-id <inbox_id> --destinations ops@example.com
```

`PUT /v0/inboxes/{inbox_id}/forwarding`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes lists`

#### `agentmail inboxes lists create`

**CLI:**
```bash
agentmail inboxes lists create --inbox-id <inbox_id> --direction <direction> --type <type> --entry user@example.com
```

`POST /v0/inboxes/{inbox_id}/lists/{direction}/{type}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes lists delete`

**CLI:**
```bash
agentmail inboxes lists delete --inbox-id <inbox_id> --direction <direction> --type <type> --entry <entry>
```

`DELETE /v0/inboxes/{inbox_id}/lists/{direction}/{type}/{entry}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--entry` | `string` | Yes | Email address or domain. |

#### `agentmail inboxes lists get`

**CLI:**
```bash
agentmail inboxes lists get --inbox-id <inbox_id> --direction <direction> --type <type> --entry <entry>
```

`GET /v0/inboxes/{inbox_id}/lists/{direction}/{type}/{entry}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--entry` | `string` | Yes | Email address or domain. |

#### `agentmail inboxes lists list`

**CLI:**
```bash
agentmail inboxes lists list --inbox-id <inbox_id> --direction <direction> --type <type>
```

`GET /v0/inboxes/{inbox_id}/lists/{direction}/{type}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

---

### `agentmail inboxes messages`

#### `agentmail inboxes messages batch-get`

Fetch metadata for up to 500 messages in one request. Missing or
restricted IDs are silently omitted; compare `count` against `limit`
to detect misses.

**CLI:**
```bash
agentmail inboxes messages batch-get --inbox-id <inbox_id> --message-ids <id1> --message-ids <id2>
```

`POST /v0/inboxes/{inbox_id}/messages/batch-get`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes messages batch-update`

Apply one label change to up to 50 messages in a single request. The
same add_labels and remove_labels apply to every message id, and at
least one of them must be provided. The update is atomic: either all
resolved messages are updated or none are. Missing or restricted ids
are silently excluded; compare `count` against `limit` to detect
exclusions.

**CLI:**
```bash
agentmail inboxes messages batch-update --inbox-id <inbox_id> --message-ids <id1> --message-ids <id2> --add-labels read --remove-labels unread
```

`POST /v0/inboxes/{inbox_id}/messages/batch-update`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes messages create-agent-armor-feedback` `[PRE RELEASE]`

Tell us whether Agent Armor's verdict on a message was right. The message needs a completed result. A message
accepts up to 20 pieces of feedback. Requires permission to read the message.

`POST /v0/inboxes/{inbox_id}/messages/{message_id}/agent-armor/feedback`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--message-id` | `MessageId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes messages delete`

Permanently deletes a message.

**CLI:**
```bash
agentmail inboxes messages delete --inbox-id <inbox_id> --message-id <message_id>
```

`DELETE /v0/inboxes/{inbox_id}/messages/{message_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--message-id` | `MessageId` | Yes |  |

#### `agentmail inboxes messages forward`

**CLI:**
```bash
agentmail inboxes messages forward --inbox-id <inbox_id> --message-id <message_id> --to recipient@example.com
```

`POST /v0/inboxes/{inbox_id}/messages/{message_id}/forward`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--message-id` | `MessageId` | Yes |  |
| `--idempotency-key` | `string` | No | Unique key that makes a send idempotent. A retry carrying the same key returns the original message instead of sending a second email; reusing a key with a different request returns a 409 conflict. Keys expire 24 hours after the send completes. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes messages get`

**CLI:**
```bash
agentmail inboxes messages get --inbox-id <inbox_id> --message-id <message_id>
```

`GET /v0/inboxes/{inbox_id}/messages/{message_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--message-id` | `MessageId` | Yes |  |

#### `agentmail inboxes messages get-attachment`

**CLI:**
```bash
agentmail inboxes messages get-attachment --inbox-id <inbox_id> --message-id <message_id> --attachment-id <attachment_id>
```

`GET /v0/inboxes/{inbox_id}/messages/{message_id}/attachments/{attachment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--message-id` | `MessageId` | Yes |  |
| `--attachment-id` | `AttachmentId` | Yes |  |

#### `agentmail inboxes messages get-raw`

**CLI:**
```bash
agentmail inboxes messages get-raw --inbox-id <inbox_id> --message-id <message_id>
```

`GET /v0/inboxes/{inbox_id}/messages/{message_id}/raw`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--message-id` | `MessageId` | Yes |  |

#### `agentmail inboxes messages list`

Lists messages in the inbox, most recent first. Pass `from`, `to`, or
`subject` to filter by substring. Filtered requests are served by
search, which caps `limit` at 100. For relevance-ranked full-text
search across sender, recipients, subject, and message body, use
`Search Messages`.

**CLI:**
```bash
agentmail inboxes messages list --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}/messages`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--labels` | `Labels` | No |  |
| `--before` | `Before` | No |  |
| `--after` | `After` | No |  |
| `--ascending` | `Ascending` | No |  |
| `--include-spam` | `IncludeSpam` | No |  |
| `--include-blocked` | `IncludeBlocked` | No |  |
| `--include-unauthenticated` | `IncludeUnauthenticated` | No |  |
| `--include-trash` | `IncludeTrash` | No |  |
| `--from` | `string[]` | No | Filter to messages whose sender contains this value (substring match). Repeatable; all values must match. |
| `--to` | `string[]` | No | Filter to messages whose recipients (to, cc, or bcc) contain this value (substring match). Repeatable; all values must match. |
| `--subject` | `string[]` | No | Filter to messages whose subject contains this value (substring match). Repeatable; all values must match. |

#### `agentmail inboxes messages release-agent-armor-message` `[PRE RELEASE]`

Release a message Agent Armor held for review in hold mode: your agents are sent its `message.received`
event, `message.security.override` is sent too, in either order, and its `agent-armor-held` label is removed.
Only a message whose verdict is `review` and that is still held can be released; anything else answers `409`.
Repeating a release with the same reason and the same API key returns the first release; any other repeat
answers `409`.

Requires the opt-in `agent_armor_release` permission and permission to read the message. An organization
admin can also release from the console.

`POST /v0/inboxes/{inbox_id}/messages/{message_id}/agent-armor/release`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--message-id` | `MessageId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes messages reply`

**CLI:**
```bash
agentmail inboxes messages reply --inbox-id <inbox_id> --message-id <message_id> --text "Reply text"
```

`POST /v0/inboxes/{inbox_id}/messages/{message_id}/reply`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--message-id` | `MessageId` | Yes |  |
| `--idempotency-key` | `string` | No | Unique key that makes a send idempotent. A retry carrying the same key returns the original message instead of sending a second email; reusing a key with a different request returns a 409 conflict. Keys expire 24 hours after the send completes. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes messages reply-all`

**CLI:**
```bash
agentmail inboxes messages reply-all --inbox-id <inbox_id> --message-id <message_id> --text "Reply text"
```

`POST /v0/inboxes/{inbox_id}/messages/{message_id}/reply-all`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--message-id` | `MessageId` | Yes |  |
| `--idempotency-key` | `string` | No | Unique key that makes a send idempotent. A retry carrying the same key returns the original message instead of sending a second email; reusing a key with a different request returns a 409 conflict. Keys expire 24 hours after the send completes. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes messages search`

Full-text search across messages in the inbox, ranked by relevance. The
query is matched against the sender, recipients, and subject (substring)
and the message body (tokenized full text). Spam, trash, blocked, and
unauthenticated messages are always excluded. `limit` cannot exceed 100.

`GET /v0/inboxes/{inbox_id}/messages/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--q` | `Query` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--before` | `Before` | No |  |
| `--after` | `After` | No |  |

#### `agentmail inboxes messages send`

**CLI:**
```bash
agentmail inboxes messages send --inbox-id <inbox_id> --to recipient@example.com --subject "Hello" --text "Body"
```

`POST /v0/inboxes/{inbox_id}/messages/send`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--idempotency-key` | `string` | No | Unique key that makes a send idempotent. A retry carrying the same key returns the original message instead of sending a second email; reusing a key with a different request returns a 409 conflict. Keys expire 24 hours after the send completes. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes messages update`

**CLI:**
```bash
agentmail inboxes messages update --inbox-id <inbox_id> --message-id <message_id> --add-labels read --remove-labels unread
```

`PATCH /v0/inboxes/{inbox_id}/messages/{message_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--message-id` | `MessageId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes metrics`

#### `agentmail inboxes metrics query-events`

Counts of email events (sent, delivered, bounced, etc.) over time for
the inbox. Defaults to the last 24 hours; `start` must be within the
last 90 days, and a future `end` is clamped to now. Omit `period` for
individual event counts, or set it to sum counts into buckets of that
many seconds.

**CLI:**
```bash
agentmail inboxes metrics query-events --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}/metrics/events`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--event-types` | `MetricEventTypes` | No |  |
| `--start` | `Start` | No |  |
| `--end` | `End` | No |  |
| `--period` | `Period` | No |  |
| `--limit` | `MetricLimit` | No |  |
| `--descending` | `Descending` | No |  |

#### `agentmail inboxes metrics query-rates`

Rolling bounce and complaint rates for the inbox. At each `period`
grid point, the bounced (or complained) messages over the preceding
`window` divided by the messages sent over the same window, with the
send count alongside. Account moderation evaluates the organization-wide
rate, so use the organization endpoint to see the number it acts on;
the inbox view shows which inboxes contribute. Defaults to the rolling
24-hour rate sampled hourly over the last day; `start` must be within
the last 90 days, `window` must be a whole multiple of `period`, and
the range plus window divided by `period` must not exceed 1000
buckets.

**CLI:**
```bash
agentmail inboxes metrics query-rates --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}/metrics/rates`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--rate-types` | `RateTypes` | No |  |
| `--start` | `Start` | No |  |
| `--end` | `End` | No |  |
| `--period` | `RatePeriod` | No |  |
| `--window` | `Window` | No |  |
| `--limit` | `MetricLimit` | No |  |
| `--descending` | `Descending` | No |  |

#### `agentmail inboxes metrics query-usage`

Cumulative usage series for the inbox. Each point is the running total
of the usage type at that timestamp, not the change within the bucket.
Inbox-scoped queries carry `storage_bytes`, `message_count`, and
`thread_count`; requested types that don't apply to the scope are
ignored. Defaults to the last 24 hours; `start` must be within the
last 90 days, and a future `end` is clamped to now. The range divided
by `period` must not exceed 1000 buckets.

`GET /v0/inboxes/{inbox_id}/metrics/usage`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--usage-types` | `UsageTypes` | No |  |
| `--start` | `Start` | No |  |
| `--end` | `End` | No |  |
| `--period` | `Period` | No |  |
| `--limit` | `MetricLimit` | No |  |
| `--descending` | `Descending` | No |  |

---

### `agentmail inboxes smart-labels`

#### `agentmail inboxes smart-labels delete` `[PRE RELEASE]`

Remove all of this inbox's smart labels, so it uses only its pod's and the organization's.
Labels they already added stay on their messages. Succeeds when the inbox defines none. Needs an
API key with `inbox_update`, in an organization that has completed agent verification. It
doesn't need AgentMail Labs.

**CLI:**
```bash
agentmail inboxes smart-labels delete --inbox-id <inbox_id>
```

`DELETE /v0/inboxes/{inbox_id}/smart-labels`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |

#### `agentmail inboxes smart-labels get` `[PRE RELEASE]`

Get the smart labels this inbox defines, and in `inherited` its pod's and the organization's.
The inbox uses all of them. An inbox's smart label replaces any pod or organization smart
label of the same name, and `overridden` marks the inherited ones replaced.

**CLI:**
```bash
agentmail inboxes smart-labels get --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}/smart-labels`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |

#### `agentmail inboxes smart-labels update` `[PRE RELEASE]`

Set this inbox's smart labels. The list replaces the inbox's current one. Needs an API key with
`inbox_update`, in an organization that has completed agent verification and is in AgentMail
Labs.

**CLI:**
```bash
agentmail inboxes smart-labels update --inbox-id <inbox_id> --json '{"smart_labels": [{"name": "pr-review", "description": "Is someone asking me to review a pull request?"}]}'
```

`PUT /v0/inboxes/{inbox_id}/smart-labels`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes threads`

#### `agentmail inboxes threads delete`

Permanently deletes a thread and all of its messages.

**CLI:**
```bash
agentmail inboxes threads delete --inbox-id <inbox_id> --thread-id <thread_id>
```

`DELETE /v0/inboxes/{inbox_id}/threads/{thread_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--thread-id` | `ThreadId` | Yes |  |

#### `agentmail inboxes threads get`

**CLI:**
```bash
agentmail inboxes threads get --inbox-id <inbox_id> --thread-id <thread_id>
```

`GET /v0/inboxes/{inbox_id}/threads/{thread_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--thread-id` | `ThreadId` | Yes |  |
| `--limit` | `Limit` | No | Maximum number of messages to return. Cannot exceed 100. |
| `--page-token` | `PageToken` | No | Token returned by the previous response for retrieving the next, older page. |

#### `agentmail inboxes threads get-attachment`

**CLI:**
```bash
agentmail inboxes threads get-attachment --inbox-id <inbox_id> --thread-id <thread_id> --attachment-id <attachment_id>
```

`GET /v0/inboxes/{inbox_id}/threads/{thread_id}/attachments/{attachment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--thread-id` | `ThreadId` | Yes |  |
| `--attachment-id` | `AttachmentId` | Yes |  |

#### `agentmail inboxes threads list`

Lists threads in the inbox, most recent first. Pass `senders`,
`recipients`, or `subject` to filter by substring. Filtered requests are
served by search, which caps `limit` at 100. For relevance-ranked
full-text search, use `Search Threads`.

**CLI:**
```bash
agentmail inboxes threads list --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}/threads`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--labels` | `Labels` | No |  |
| `--before` | `Before` | No |  |
| `--after` | `After` | No |  |
| `--ascending` | `Ascending` | No |  |
| `--include-spam` | `IncludeSpam` | No |  |
| `--include-blocked` | `IncludeBlocked` | No |  |
| `--include-unauthenticated` | `IncludeUnauthenticated` | No |  |
| `--include-trash` | `IncludeTrash` | No |  |
| `--senders` | `string[]` | No | Filter to threads whose senders contain this value (substring match). Repeatable; all values must match. |
| `--recipients` | `string[]` | No | Filter to threads whose recipients contain this value (substring match). Repeatable; all values must match. |
| `--subject` | `string[]` | No | Filter to threads whose subject contains this value (substring match). Repeatable; all values must match. |

#### `agentmail inboxes threads search`

Full-text search across threads in the inbox, ranked by relevance. The
query is matched against senders, recipients, and subject (substring)
and the message body (tokenized full text). Spam, trash, blocked, and
unauthenticated threads are always excluded. `limit` cannot exceed 100.

`GET /v0/inboxes/{inbox_id}/threads/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--q` | `Query` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--before` | `Before` | No |  |
| `--after` | `After` | No |  |

#### `agentmail inboxes threads update`

Updates thread labels. Cannot add or remove system labels (sent, received, bounced, etc.). Rejects requests with a `422` for threads with 100 or more messages.

`PATCH /v0/inboxes/{inbox_id}/threads/{thread_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--thread-id` | `ThreadId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes webhooks`

#### `agentmail inboxes webhooks create`

Create a webhook scoped to this inbox.

**CLI:**
```bash
agentmail inboxes webhooks create --inbox-id <inbox_id> --url https://example.com/webhook --event-types message.received
```

`POST /v0/inboxes/{inbox_id}/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes webhooks delete`

**CLI:**
```bash
agentmail inboxes webhooks delete --inbox-id <inbox_id> --webhook-id <webhook_id>
```

`DELETE /v0/inboxes/{inbox_id}/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail inboxes webhooks get`

**CLI:**
```bash
agentmail inboxes webhooks get --inbox-id <inbox_id> --webhook-id <webhook_id>
```

`GET /v0/inboxes/{inbox_id}/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail inboxes webhooks get-headers`

List the names of custom HTTP headers included with deliveries to this inbox-scoped webhook.
Header values are write-only and are never returned.

`GET /v0/inboxes/{inbox_id}/webhooks/{webhook_id}/headers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail inboxes webhooks list`

**CLI:**
```bash
agentmail inboxes webhooks list --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail inboxes webhooks rotate-secret`

Replace the inbox-scoped webhook's signing secret and return the webhook with the new one.
The previous secret also signs deliveries for `grace_period_seconds` (24 hours by default).

`POST /v0/inboxes/{inbox_id}/webhooks/{webhook_id}/rotate-secret`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--idempotency-key` | `string` | No | A retry with the same key returns the first attempt's secret instead of rotating again. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes webhooks update`

**CLI:**
```bash
agentmail inboxes webhooks update --inbox-id <inbox_id> --webhook-id <webhook_id> --event-types message.received
```

`PATCH /v0/inboxes/{inbox_id}/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes webhooks update-headers`

Atomically set, replace, or remove custom HTTP headers included with deliveries to this
inbox-scoped webhook. Header values remain write-only.

`PATCH /v0/inboxes/{inbox_id}/webhooks/{webhook_id}/headers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail inboxes webhooks polling`

#### `agentmail inboxes webhooks polling create`

Create a polling webhook scoped to this inbox and return the `token` that reads it.

**CLI:**
```bash
agentmail inboxes webhooks polling create --inbox-id <inbox_id> --client-id my-agent --event-types message.received
```

`POST /v0/inboxes/{inbox_id}/webhooks/polling`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail inboxes webhooks polling delete`

**CLI:**
```bash
agentmail inboxes webhooks polling delete --inbox-id <inbox_id> --webhook-id <webhook_id>
```

`DELETE /v0/inboxes/{inbox_id}/webhooks/polling/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail inboxes webhooks polling get`

**CLI:**
```bash
agentmail inboxes webhooks polling get --inbox-id <inbox_id> --webhook-id <webhook_id>
```

`GET /v0/inboxes/{inbox_id}/webhooks/polling/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail inboxes webhooks polling list`

Lists the polling webhooks created through this inbox route.

**CLI:**
```bash
agentmail inboxes webhooks polling list --inbox-id <inbox_id>
```

`GET /v0/inboxes/{inbox_id}/webhooks/polling`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail inboxes webhooks polling update`

Pause or resume a polling webhook created through this inbox route.

**CLI:**
```bash
agentmail inboxes webhooks polling update --inbox-id <inbox_id> --webhook-id <webhook_id> --enabled=false
```

`PATCH /v0/inboxes/{inbox_id}/webhooks/polling/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail lists`

#### `agentmail lists create`

**CLI:**
```bash
agentmail lists create --direction <direction> --type <type> --entry user@example.com
```

`POST /v0/lists/{direction}/{type}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail lists delete`

**CLI:**
```bash
agentmail lists delete --direction <direction> --type <type> --entry <entry>
```

`DELETE /v0/lists/{direction}/{type}/{entry}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--entry` | `string` | Yes | Email address or domain. |

#### `agentmail lists get`

**CLI:**
```bash
agentmail lists get --direction <direction> --type <type> --entry <entry>
```

`GET /v0/lists/{direction}/{type}/{entry}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--entry` | `string` | Yes | Email address or domain. |

#### `agentmail lists list`

**CLI:**
```bash
agentmail lists list --direction <direction> --type <type>
```

`GET /v0/lists/{direction}/{type}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

---

### `agentmail metrics`

#### `agentmail metrics query-events`

Counts of email events (sent, delivered, bounced, etc.) over time for
the organization. Defaults to the last 24 hours; `start` must be within
the last 90 days, and a future `end` is clamped to now. Omit `period`
for individual event counts, or set it to sum counts into buckets of
that many seconds.

**CLI:**
```bash
agentmail metrics query-events
```

`GET /v0/metrics/events`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--event-types` | `MetricEventTypes` | No |  |
| `--start` | `Start` | No |  |
| `--end` | `End` | No |  |
| `--period` | `Period` | No |  |
| `--limit` | `MetricLimit` | No |  |
| `--descending` | `Descending` | No |  |

#### `agentmail metrics query-rates`

Rolling bounce and complaint rates for the organization. At each
`period` grid point, the bounced (or complained) messages over the
preceding `window` divided by the messages sent over the same window,
with the send count alongside so you can see the volume behind
it. AgentMail weighs bounce and complaint signals when deciding
whether to suspend an account's sending, so keep both rates low.
Defaults to the rolling 24-hour rate sampled hourly over the
last day; `start` must be within the last 90 days, `window` must be a
whole multiple of `period`, and the range plus window divided by
`period` must not exceed 1000 buckets.

**CLI:**
```bash
agentmail metrics query-rates
```

`GET /v0/metrics/rates`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--rate-types` | `RateTypes` | No |  |
| `--start` | `Start` | No |  |
| `--end` | `End` | No |  |
| `--period` | `RatePeriod` | No |  |
| `--window` | `Window` | No |  |
| `--limit` | `MetricLimit` | No |  |
| `--descending` | `Descending` | No |  |

#### `agentmail metrics query-usage`

Cumulative usage series for the organization. Each point is the running
total of the usage type at that timestamp, not the change within the
bucket. Defaults to the last 24 hours; `start` must be within the last
90 days, and a future `end` is clamped to now. The range divided by
`period` must not exceed 1000 buckets.

`GET /v0/metrics/usage`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--usage-types` | `UsageTypes` | No |  |
| `--start` | `Start` | No |  |
| `--end` | `End` | No |  |
| `--period` | `Period` | No |  |
| `--limit` | `MetricLimit` | No |  |
| `--descending` | `Descending` | No |  |

---

### `agentmail organizations`

#### `agentmail organizations get`

Returns the organization for the authenticated API key (usage limits, counts, and billing metadata).

**CLI:**
```bash
agentmail organizations get
```

`GET /v0/organizations`

#### `agentmail organizations get-labs`

Returns whether the organization is in AgentMail Labs, which turns on features that are still in preview, such as [Agent Armor](https://docs.agentmail.to/agent-armor). Requires an organization-scoped API key.

**CLI:**
```bash
agentmail organizations get-labs
```

`GET /v0/organizations/labs`

#### `agentmail organizations join-labs`

Joins AgentMail Labs for the whole organization, which turns on every feature in Labs for every inbox. Joining again has no effect. There is no leave on the API; an organization admin can leave in the console under [Settings, then Labs](https://console.agentmail.to/dashboard/settings/labs).

Join only when your organization has decided to. Get Labs reads the same for an organization that never joined and one whose admin left Labs on purpose, so don't join just because `enabled` is `false`.

Requires an organization-scoped API key with no permissions restriction, and a verified organization. API keys see the change within five minutes. Where Labs isn't offered (`available` is `false` on Get Labs), joining returns `403`.

**CLI:**
```bash
agentmail organizations join-labs
```

`POST /v0/organizations/labs`

---

### `agentmail pods`

#### `agentmail pods create`

**CLI:**
```bash
agentmail pods create --client-id my-pod
```

`POST /v0/pods`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods delete`

**CLI:**
```bash
agentmail pods delete --pod-id <pod_id>
```

`DELETE /v0/pods/{pod_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |

#### `agentmail pods get`

**CLI:**
```bash
agentmail pods get --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |

#### `agentmail pods list`

**CLI:**
```bash
agentmail pods list
```

`GET /v0/pods`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail pods search`

Search Pods

`GET /v0/pods/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--q` | `string` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

---

### `agentmail pods accounts`

#### `agentmail pods accounts get`

Returns one account held by inboxes in the pod. An account elsewhere is a 404. Requires
`inbox_read`.

`GET /v0/pods/{pod_id}/accounts/{account_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--account-id` | `AccountId` | Yes |  |

#### `agentmail pods accounts list`

Lists accounts held by inboxes in the pod, across all apps. Requires `inbox_read`.

`GET /v0/pods/{pod_id}/accounts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

---

### `agentmail pods api-keys`

#### `agentmail pods api-keys create`

**CLI:**
```bash
agentmail pods api-keys create --pod-id <pod_id> --name "My Key"
```

`POST /v0/pods/{pod_id}/api-keys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods api-keys delete`

**CLI:**
```bash
agentmail pods api-keys delete --pod-id <pod_id> --api-key-id <api_key_id>
```

`DELETE /v0/pods/{pod_id}/api-keys/{api_key_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--api-key-id` | `ApiKeyId` | Yes |  |

#### `agentmail pods api-keys list`

**CLI:**
```bash
agentmail pods api-keys list --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}/api-keys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

#### `agentmail pods api-keys update`

**CLI:**
```bash
agentmail pods api-keys update --pod-id <pod_id> --api-key-id <api_key_id> --name "Renamed"
```

`PATCH /v0/pods/{pod_id}/api-keys/{api_key_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--api-key-id` | `ApiKeyId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail pods audit-logs`

#### `agentmail pods audit-logs list`

Every create, update, and delete in the pod, with who made it, when, and which resources
it applied to. Paging, ordering, and the 60-second delay on ascending reads work as in
[List Audit Logs](/api-reference/audit-logs/list).

Requires the `audit_log_read` permission. An organization-scoped key can read any pod; a
pod-scoped key reads only its own. An inbox-scoped key gets a `403`.
See [Audit Log](/audit-log).

`GET /v0/pods/{pod_id}/audit-logs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No | Read oldest first. Use `true` to poll: the page ends 60 seconds before now, and
`next_page_token` is always returned. |
| `--after` | `After` | No | Return events stored at or after this time, in UTC. Without `after` or a
`page_token`, an ascending read starts at the oldest event kept. |
| `--before` | `Before` | No | Return events stored before this time, in UTC. Must be later than `after`. |

---

### `agentmail pods browsers`

#### `agentmail pods browsers create`

Create Pod Browser

`POST /v0/pods/{pod_id}/browsers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods browsers get`

Get Pod Browser

`GET /v0/pods/{pod_id}/browsers/{browser_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--browser-id` | `BrowserId` | Yes |  |

#### `agentmail pods browsers list`

List Pod Browsers

`GET /v0/pods/{pod_id}/browsers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |
| `--status` | `BrowserStatus[]` | No |  |

#### `agentmail pods browsers update`

Stop Pod Browser

`PATCH /v0/pods/{pod_id}/browsers/{browser_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--browser-id` | `BrowserId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail pods credentials`

#### `agentmail pods credentials assert`

Sign In With Pod Passkey

`POST /v0/pods/{pod_id}/credentials/assert`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods credentials create`

Create Pod Credential

`POST /v0/pods/{pod_id}/credentials`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods credentials delete`

Delete Pod Credential

`DELETE /v0/pods/{pod_id}/credentials/{credential_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |

#### `agentmail pods credentials get`

Get Pod Credential

`GET /v0/pods/{pod_id}/credentials/{credential_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |

#### `agentmail pods credentials list`

List Pod Credentials

`GET /v0/pods/{pod_id}/credentials`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `boolean` | No |  |
| `--origin` | `string` | No |  |
| `--rp-id` | `string` | No |  |
| `--site` | `string` | No |  |
| `--name` | `string` | No |  |

#### `agentmail pods credentials proxy`

Sends one request to the credential's API with its stored key added, and returns the API's whole answer as JSON.

To stream the answer, or to call the API with its own SDK, use the stream route instead: see [Streaming API Calls With a Stored Key](https://docs.agentmail.to/proxy-stream).

`POST /v0/pods/{pod_id}/credentials/{credential_id}/proxy`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods credentials register`

Register Pod Passkey

`POST /v0/pods/{pod_id}/credentials/register`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods credentials retrieve`

Retrieve Pod Credential

`POST /v0/pods/{pod_id}/credentials/{credential_id}/retrieve`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods credentials rotate`

Rotate Pod Credential

`POST /v0/pods/{pod_id}/credentials/{credential_id}/rotate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods credentials search`

Search Pod Credentials

`GET /v0/pods/{pod_id}/credentials/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--q` | `string` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

#### `agentmail pods credentials sign`

Sign With Pod Credential

`POST /v0/pods/{pod_id}/credentials/{credential_id}/sign`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods credentials update`

Update Pod Credential

`PATCH /v0/pods/{pod_id}/credentials/{credential_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--credential-id` | `CredentialId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail pods domains`

#### `agentmail pods domains create`

**CLI:**
```bash
agentmail pods domains create --pod-id <pod_id> --domain example.com
```

`POST /v0/pods/{pod_id}/domains`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods domains delete`

**CLI:**
```bash
agentmail pods domains delete --pod-id <pod_id> --domain-id <domain_id>
```

`DELETE /v0/pods/{pod_id}/domains/{domain_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--domain-id` | `DomainId` | Yes |  |

#### `agentmail pods domains get`

**CLI:**
```bash
agentmail pods domains get --pod-id <pod_id> --domain-id <domain_id>
```

`GET /v0/pods/{pod_id}/domains/{domain_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--domain-id` | `DomainId` | Yes |  |

#### `agentmail pods domains get-zone-file`

**CLI:**
```bash
agentmail pods domains get-zone-file --pod-id <pod_id> --domain-id <domain_id>
```

`GET /v0/pods/{pod_id}/domains/{domain_id}/zone-file`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--domain-id` | `DomainId` | Yes |  |

#### `agentmail pods domains list`

**CLI:**
```bash
agentmail pods domains list --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}/domains`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |
| `--include-organization` | `IncludeOrganization` | No |  |

#### `agentmail pods domains search`

Search Domains

`GET /v0/pods/{pod_id}/domains/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--q` | `string` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--include-organization` | `IncludeOrganization` | No |  |

#### `agentmail pods domains update`

**CLI:**
```bash
agentmail pods domains update --pod-id <pod_id> --domain-id <domain_id>
```

`PATCH /v0/pods/{pod_id}/domains/{domain_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--domain-id` | `DomainId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods domains verify`

**CLI:**
```bash
agentmail pods domains verify --pod-id <pod_id> --domain-id <domain_id>
```

`POST /v0/pods/{pod_id}/domains/{domain_id}/verify`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--domain-id` | `DomainId` | Yes |  |

---

### `agentmail pods drafts`

#### `agentmail pods drafts get`

**CLI:**
```bash
agentmail pods drafts get --pod-id <pod_id> --draft-id <draft_id>
```

`GET /v0/pods/{pod_id}/drafts/{draft_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--draft-id` | `DraftId` | Yes |  |

#### `agentmail pods drafts get-attachment`

**CLI:**
```bash
agentmail pods drafts get-attachment --pod-id <pod_id> --draft-id <draft_id> --attachment-id <attachment_id>
```

`GET /v0/pods/{pod_id}/drafts/{draft_id}/attachments/{attachment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--draft-id` | `DraftId` | Yes |  |
| `--attachment-id` | `AttachmentId` | Yes |  |

#### `agentmail pods drafts list`

**CLI:**
```bash
agentmail pods drafts list --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}/drafts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--labels` | `Labels` | No |  |
| `--before` | `Before` | No |  |
| `--after` | `After` | No |  |
| `--ascending` | `Ascending` | No |  |

---

### `agentmail pods forwarding`

#### `agentmail pods forwarding delete`

Remove this pod's own forwarding, so the pod uses the organization's forwarding again. Verified
addresses stay verified. Returns `not_found` when the pod sets no forwarding.

**CLI:**
```bash
agentmail pods forwarding delete --pod-id <pod_id>
```

`DELETE /v0/pods/{pod_id}/forwarding`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |

#### `agentmail pods forwarding get`

Get the forwarding this pod sets. Its inboxes that set no forwarding of their own use this
list. When the pod sets nothing, `destinations` is `null` and the pod uses the organization's
forwarding.

**CLI:**
```bash
agentmail pods forwarding get --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}/forwarding`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |

#### `agentmail pods forwarding update`

Set the addresses this pod forwards to. The list replaces the pod's current one and the
organization's list for this pod; lists are never combined. Send an empty list to stop
forwarding in this pod even when the organization forwards. An address that is not verified is
saved but receives nothing until it is verified.

**CLI:**
```bash
agentmail pods forwarding update --pod-id <pod_id> --destinations ops@example.com
```

`PUT /v0/pods/{pod_id}/forwarding`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail pods inboxes`

#### `agentmail pods inboxes create`

**CLI:**
```bash
agentmail pods inboxes create --pod-id <pod_id> --username myagent --domain example.com
```

`POST /v0/pods/{pod_id}/inboxes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods inboxes delete`

Deletion is asynchronous. A `202` means it has started. While it runs, requests for this inbox return `409` `resource_deleting`. Poll `GET /v0/pods/{pod_id}/inboxes/{inbox_id}` until it returns `404`, then the address is free. If the inbox still has its own API keys, delete returns `409` `cannot_delete`: revoke those keys first.

**CLI:**
```bash
agentmail pods inboxes delete --pod-id <pod_id> --inbox-id <inbox_id>
```

`DELETE /v0/pods/{pod_id}/inboxes/{inbox_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--inbox-id` | `inboxesInboxId` | Yes |  |

#### `agentmail pods inboxes get`

**CLI:**
```bash
agentmail pods inboxes get --pod-id <pod_id> --inbox-id <inbox_id>
```

`GET /v0/pods/{pod_id}/inboxes/{inbox_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--inbox-id` | `inboxesInboxId` | Yes |  |

#### `agentmail pods inboxes list`

**CLI:**
```bash
agentmail pods inboxes list --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}/inboxes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail pods inboxes search`

Searches inboxes in the pod by address, display name or client ID.
Address and display name match word prefixes. Client IDs match any
substring, ignoring case. Exact addresses rank first. `limit`
cannot exceed 100. A page can be empty and still carry a
`next_page_token`; keep paging until the token is absent.

`GET /v0/pods/{pod_id}/inboxes/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--q` | `string` | Yes | Address, display name or client ID to search for. Must be 2 to 256 characters. |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

#### `agentmail pods inboxes update`

**CLI:**
```bash
agentmail pods inboxes update --pod-id <pod_id> --inbox-id <inbox_id>
```

`PATCH /v0/pods/{pod_id}/inboxes/{inbox_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--inbox-id` | `inboxesInboxId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail pods lists`

#### `agentmail pods lists create`

**CLI:**
```bash
agentmail pods lists create --pod-id <pod_id> --direction <direction> --type <type> --entry user@example.com
```

`POST /v0/pods/{pod_id}/lists/{direction}/{type}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods lists delete`

**CLI:**
```bash
agentmail pods lists delete --pod-id <pod_id> --direction <direction> --type <type> --entry <entry>
```

`DELETE /v0/pods/{pod_id}/lists/{direction}/{type}/{entry}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--entry` | `string` | Yes | Email address or domain. |

#### `agentmail pods lists get`

**CLI:**
```bash
agentmail pods lists get --pod-id <pod_id> --direction <direction> --type <type> --entry <entry>
```

`GET /v0/pods/{pod_id}/lists/{direction}/{type}/{entry}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--entry` | `string` | Yes | Email address or domain. |

#### `agentmail pods lists list`

**CLI:**
```bash
agentmail pods lists list --pod-id <pod_id> --direction <direction> --type <type>
```

`GET /v0/pods/{pod_id}/lists/{direction}/{type}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--direction` | `Direction` | Yes |  |
| `--type` | `ListType` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |

---

### `agentmail pods metrics`

#### `agentmail pods metrics query-events`

Counts of email events (sent, delivered, bounced, etc.) over time for
the pod. Defaults to the last 24 hours; `start` must be within the last
90 days, and a future `end` is clamped to now. Omit `period` for
individual event counts, or set it to sum counts into buckets of that
many seconds.

**CLI:**
```bash
agentmail pods metrics query-events --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}/metrics/events`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--event-types` | `MetricEventTypes` | No |  |
| `--start` | `Start` | No |  |
| `--end` | `End` | No |  |
| `--period` | `Period` | No |  |
| `--limit` | `MetricLimit` | No |  |
| `--descending` | `Descending` | No |  |

#### `agentmail pods metrics query-rates`

Rolling bounce and complaint rates for the pod. At each `period` grid
point, the bounced (or complained) messages over the preceding
`window` divided by the messages sent over the same window, with the
send count alongside. Account moderation evaluates the organization-wide
rate, so use the organization endpoint to see the number it acts on;
the pod view shows which pods contribute. Defaults to the rolling
24-hour rate sampled hourly over the last day; `start` must be within
the last 90 days, `window` must be a whole multiple of `period`, and
the range plus window divided by `period` must not exceed 1000
buckets.

**CLI:**
```bash
agentmail pods metrics query-rates --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}/metrics/rates`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--rate-types` | `RateTypes` | No |  |
| `--start` | `Start` | No |  |
| `--end` | `End` | No |  |
| `--period` | `RatePeriod` | No |  |
| `--window` | `Window` | No |  |
| `--limit` | `MetricLimit` | No |  |
| `--descending` | `Descending` | No |  |

#### `agentmail pods metrics query-usage`

Cumulative usage series for the pod. Each point is the running total of
the usage type at that timestamp, not the change within the bucket.
Pod-scoped queries carry every usage type except `pod_count`; requested
types that don't apply to the scope are ignored. Defaults to the last
24 hours; `start` must be within the last 90 days, and a future `end`
is clamped to now. The range divided by `period` must not exceed 1000
buckets.

`GET /v0/pods/{pod_id}/metrics/usage`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--usage-types` | `UsageTypes` | No |  |
| `--start` | `Start` | No |  |
| `--end` | `End` | No |  |
| `--period` | `Period` | No |  |
| `--limit` | `MetricLimit` | No |  |
| `--descending` | `Descending` | No |  |

---

### `agentmail pods smart-labels`

#### `agentmail pods smart-labels delete` `[PRE RELEASE]`

Remove all of this pod's smart labels, so its inboxes use only the organization's and their
own. Labels they already added stay on their messages. Succeeds when the pod defines none. Needs
an organization- or pod-scoped API key with `pod_update`, in an organization that has completed
agent verification. It doesn't need AgentMail Labs.

**CLI:**
```bash
agentmail pods smart-labels delete --pod-id <pod_id>
```

`DELETE /v0/pods/{pod_id}/smart-labels`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |

#### `agentmail pods smart-labels get` `[PRE RELEASE]`

Get the smart labels this pod defines, and in `inherited` the organization's. Every inbox in
the pod uses both, unless the inbox defines a smart label with the same name. A pod's smart
label replaces the organization's of the same name.

**CLI:**
```bash
agentmail pods smart-labels get --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}/smart-labels`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |

#### `agentmail pods smart-labels update` `[PRE RELEASE]`

Set this pod's smart labels. The list replaces the pod's current one. Needs an organization-
or pod-scoped API key with `pod_update`, in an organization that has completed agent verification and is in
AgentMail Labs.

**CLI:**
```bash
agentmail pods smart-labels update --pod-id <pod_id> --json '{"smart_labels": [{"name": "urgent", "description": "Is a customer blocked right now?", "threshold": 0.9}]}'
```

`PUT /v0/pods/{pod_id}/smart-labels`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail pods threads`

#### `agentmail pods threads delete`

Permanently deletes a thread and all of its messages.

**CLI:**
```bash
agentmail pods threads delete --pod-id <pod_id> --thread-id <thread_id>
```

`DELETE /v0/pods/{pod_id}/threads/{thread_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--thread-id` | `ThreadId` | Yes |  |

#### `agentmail pods threads get`

**CLI:**
```bash
agentmail pods threads get --pod-id <pod_id> --thread-id <thread_id>
```

`GET /v0/pods/{pod_id}/threads/{thread_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--thread-id` | `ThreadId` | Yes |  |
| `--limit` | `Limit` | No | Maximum number of messages to return. Cannot exceed 100. |
| `--page-token` | `PageToken` | No | Token returned by the previous response for retrieving the next, older page. |

#### `agentmail pods threads get-attachment`

**CLI:**
```bash
agentmail pods threads get-attachment --pod-id <pod_id> --thread-id <thread_id> --attachment-id <attachment_id>
```

`GET /v0/pods/{pod_id}/threads/{thread_id}/attachments/{attachment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--thread-id` | `ThreadId` | Yes |  |
| `--attachment-id` | `AttachmentId` | Yes |  |

#### `agentmail pods threads list`

Lists threads in the pod, most recent first. Pass `senders`,
`recipients`, or `subject` to filter by substring. Filtered requests are
served by search, which caps `limit` at 100. For relevance-ranked
full-text search, use `Search Threads`.

**CLI:**
```bash
agentmail pods threads list --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}/threads`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--labels` | `Labels` | No |  |
| `--before` | `Before` | No |  |
| `--after` | `After` | No |  |
| `--ascending` | `Ascending` | No |  |
| `--include-spam` | `IncludeSpam` | No |  |
| `--include-blocked` | `IncludeBlocked` | No |  |
| `--include-unauthenticated` | `IncludeUnauthenticated` | No |  |
| `--include-trash` | `IncludeTrash` | No |  |
| `--senders` | `string[]` | No | Filter to threads whose senders contain this value (substring match). Repeatable; all values must match. |
| `--recipients` | `string[]` | No | Filter to threads whose recipients contain this value (substring match). Repeatable; all values must match. |
| `--subject` | `string[]` | No | Filter to threads whose subject contains this value (substring match). Repeatable; all values must match. |

#### `agentmail pods threads search`

Full-text search across threads in the pod, ranked by relevance. The
query is matched against senders, recipients, and subject (substring)
and the message body (tokenized full text). Spam, trash, blocked, and
unauthenticated threads are always excluded. `limit` cannot exceed 100.

`GET /v0/pods/{pod_id}/threads/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--q` | `Query` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--before` | `Before` | No |  |
| `--after` | `After` | No |  |

#### `agentmail pods threads update`

Updates thread labels. Cannot add or remove system labels (sent, received, bounced, etc.). Rejects requests with a `422` for threads with 100 or more messages.

`PATCH /v0/pods/{pod_id}/threads/{thread_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--thread-id` | `ThreadId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail pods webhooks`

#### `agentmail pods webhooks create`

Create a webhook scoped to this pod.

**CLI:**
```bash
agentmail pods webhooks create --pod-id <pod_id> --url https://example.com/webhook --event-types message.received
```

`POST /v0/pods/{pod_id}/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods webhooks delete`

**CLI:**
```bash
agentmail pods webhooks delete --pod-id <pod_id> --webhook-id <webhook_id>
```

`DELETE /v0/pods/{pod_id}/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail pods webhooks get`

**CLI:**
```bash
agentmail pods webhooks get --pod-id <pod_id> --webhook-id <webhook_id>
```

`GET /v0/pods/{pod_id}/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail pods webhooks get-headers`

List the names of custom HTTP headers included with deliveries to this pod-scoped webhook.
Header values are write-only and are never returned.

`GET /v0/pods/{pod_id}/webhooks/{webhook_id}/headers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail pods webhooks list`

**CLI:**
```bash
agentmail pods webhooks list --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail pods webhooks rotate-secret`

Replace the pod-scoped webhook's signing secret and return the webhook with the new one.
The previous secret also signs deliveries for `grace_period_seconds` (24 hours by default).

`POST /v0/pods/{pod_id}/webhooks/{webhook_id}/rotate-secret`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--idempotency-key` | `string` | No | A retry with the same key returns the first attempt's secret instead of rotating again. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods webhooks update`

**CLI:**
```bash
agentmail pods webhooks update --pod-id <pod_id> --webhook-id <webhook_id> --add-inbox-ids <inbox_id>
```

`PATCH /v0/pods/{pod_id}/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods webhooks update-headers`

Atomically set, replace, or remove custom HTTP headers included with deliveries to this
pod-scoped webhook. Header values remain write-only.

`PATCH /v0/pods/{pod_id}/webhooks/{webhook_id}/headers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail pods webhooks polling`

#### `agentmail pods webhooks polling create`

Create a polling webhook scoped to this pod and return the `token` that reads it.

**CLI:**
```bash
agentmail pods webhooks polling create --pod-id <pod_id> --client-id my-agent --event-types message.received
```

`POST /v0/pods/{pod_id}/webhooks/polling`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail pods webhooks polling delete`

**CLI:**
```bash
agentmail pods webhooks polling delete --pod-id <pod_id> --webhook-id <webhook_id>
```

`DELETE /v0/pods/{pod_id}/webhooks/polling/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail pods webhooks polling get`

**CLI:**
```bash
agentmail pods webhooks polling get --pod-id <pod_id> --webhook-id <webhook_id>
```

`GET /v0/pods/{pod_id}/webhooks/polling/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail pods webhooks polling list`

Lists the polling webhooks created through this pod route.

**CLI:**
```bash
agentmail pods webhooks polling list --pod-id <pod_id>
```

`GET /v0/pods/{pod_id}/webhooks/polling`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail pods webhooks polling update`

Pause or resume a polling webhook created through this pod route.

**CLI:**
```bash
agentmail pods webhooks polling update --pod-id <pod_id> --webhook-id <webhook_id> --enabled=false
```

`PATCH /v0/pods/{pod_id}/webhooks/polling/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pod-id` | `podsPodId` | Yes |  |
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail smart-labels`

#### `agentmail smart-labels delete` `[PRE RELEASE]`

Remove all of the organization's smart labels. Labels they already added stay on their
messages. Succeeds when the organization defines none. Needs an organization-scoped API key with
`pod_update`, in an organization that has completed agent verification. It doesn't need AgentMail Labs, so an
organization that left Labs can still remove them.

**CLI:**
```bash
agentmail smart-labels delete
```

`DELETE /v0/smart-labels`

#### `agentmail smart-labels get` `[PRE RELEASE]`

Get the smart labels the organization defines. Every inbox in the organization uses them,
unless its pod or the inbox defines a smart label with the same name. Needs an
organization-scoped API key.

**CLI:**
```bash
agentmail smart-labels get
```

`GET /v0/smart-labels`

#### `agentmail smart-labels update` `[PRE RELEASE]`

Set the organization's smart labels. The list replaces the current one. Needs an
organization-scoped API key with `pod_update`, in an organization that has completed agent verification and is in
AgentMail Labs.

**CLI:**
```bash
agentmail smart-labels update --json '{"smart_labels": [{"name": "invoice", "description": "Is this an invoice or a receipt?"}]}'
```

`PUT /v0/smart-labels`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail threads`

#### `agentmail threads delete`

Permanently deletes a thread and all of its messages.

**CLI:**
```bash
agentmail threads delete --thread-id <thread_id>
```

`DELETE /v0/threads/{thread_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--thread-id` | `ThreadId` | Yes |  |

#### `agentmail threads get`

**CLI:**
```bash
agentmail threads get --thread-id <thread_id>
```

`GET /v0/threads/{thread_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--thread-id` | `ThreadId` | Yes |  |
| `--limit` | `Limit` | No | Maximum number of messages to return. Cannot exceed 100. |
| `--page-token` | `PageToken` | No | Token returned by the previous response for retrieving the next, older page. |

#### `agentmail threads get-attachment`

**CLI:**
```bash
agentmail threads get-attachment --thread-id <thread_id> --attachment-id <attachment_id>
```

`GET /v0/threads/{thread_id}/attachments/{attachment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--thread-id` | `ThreadId` | Yes |  |
| `--attachment-id` | `AttachmentId` | Yes |  |

#### `agentmail threads list`

Lists threads, most recent first. Pass `senders`, `recipients`, or
`subject` to filter by substring. Filtered requests are served by
search, which caps `limit` at 100. For relevance-ranked full-text
search across senders, recipients, subject, and message body, use
`Search Threads`.

**CLI:**
```bash
agentmail threads list
```

`GET /v0/threads`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--labels` | `Labels` | No |  |
| `--before` | `Before` | No |  |
| `--after` | `After` | No |  |
| `--ascending` | `Ascending` | No |  |
| `--include-spam` | `IncludeSpam` | No |  |
| `--include-blocked` | `IncludeBlocked` | No |  |
| `--include-unauthenticated` | `IncludeUnauthenticated` | No |  |
| `--include-trash` | `IncludeTrash` | No |  |
| `--senders` | `string[]` | No | Filter to threads whose senders contain this value (substring match). Repeatable; all values must match. |
| `--recipients` | `string[]` | No | Filter to threads whose recipients contain this value (substring match). Repeatable; all values must match. |
| `--subject` | `string[]` | No | Filter to threads whose subject contains this value (substring match). Repeatable; all values must match. |

#### `agentmail threads search`

Full-text search across threads in the organization, ranked by
relevance. The query is matched against senders, recipients, and
subject (substring) and the message body (tokenized full text). Spam,
trash, blocked, and unauthenticated threads are always excluded.
`limit` cannot exceed 100.

`GET /v0/threads/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--q` | `Query` | Yes |  |
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--before` | `Before` | No |  |
| `--after` | `After` | No |  |

#### `agentmail threads update`

Updates thread labels. Cannot add or remove system labels (sent, received, bounced, etc.). Rejects requests with a `422` for threads with 100 or more messages.

`PATCH /v0/threads/{thread_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--thread-id` | `ThreadId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail webhooks`

#### `agentmail webhooks create`

**CLI:**
```bash
agentmail webhooks create --url https://example.com/webhook --event-types message.received
```

`POST /v0/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail webhooks delete`

**CLI:**
```bash
agentmail webhooks delete --webhook-id <webhook_id>
```

`DELETE /v0/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail webhooks get`

**CLI:**
```bash
agentmail webhooks get --webhook-id <webhook_id>
```

`GET /v0/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail webhooks get-headers`

List the names of custom HTTP headers included with deliveries to this webhook. Header values are
write-only and are never returned.

`GET /v0/webhooks/{webhook_id}/headers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail webhooks list`

**CLI:**
```bash
agentmail webhooks list
```

`GET /v0/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail webhooks rotate-secret`

Replace the webhook's signing secret and return the webhook with the new one. The previous secret
also signs deliveries for `grace_period_seconds` (24 hours by default).

`POST /v0/webhooks/{webhook_id}/rotate-secret`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--idempotency-key` | `string` | No | A retry with the same key returns the first attempt's secret instead of rotating again. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail webhooks update`

Update inbox or pod subscriptions, or replace the webhook's `event_types` in full when you pass a
non-empty `event_types` array (see request field docs). Inbox and pod changes use add/remove lists.

**CLI:**
```bash
agentmail webhooks update --webhook-id <webhook_id> --add-inbox-ids <inbox_id>
```

`PATCH /v0/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail webhooks update-headers`

Atomically set, replace, or remove custom HTTP headers included with deliveries to this webhook.
Header values remain write-only.

`PATCH /v0/webhooks/{webhook_id}/headers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `agentmail webhooks polling`

#### `agentmail webhooks polling create`

Creates a subscription the agent polls for events, and returns the `token` that reads it. Each
organization, pod, and inbox holds at most 10 polling webhooks; a repeat create with the same
`client_id` re-issues the token of the existing one instead of counting against that limit. While
that one is disabled, the repeat create returns `409`: enable it first.

**CLI:**
```bash
agentmail webhooks polling create --client-id my-agent --event-types message.received
```

`POST /v0/webhooks/polling`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `agentmail webhooks polling delete`

Stops delivery and invalidates the subscription's token.

**CLI:**
```bash
agentmail webhooks polling delete --webhook-id <webhook_id>
```

`DELETE /v0/webhooks/polling/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail webhooks polling get`

The `token` is never returned here: create again with the same `client_id` to get a new one.

**CLI:**
```bash
agentmail webhooks polling get --webhook-id <webhook_id>
```

`GET /v0/webhooks/polling/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--webhook-id` | `webhooksWebhookId` | Yes |  |

#### `agentmail webhooks polling list`

Lists the polling webhooks created through this route. `page_token` must come from this
endpoint; a token from another list endpoint is rejected.

**CLI:**
```bash
agentmail webhooks polling list
```

`GET /v0/webhooks/polling`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `Limit` | No |  |
| `--page-token` | `PageToken` | No |  |
| `--ascending` | `Ascending` | No |  |

#### `agentmail webhooks polling update`

Pause or resume a polling webhook with `enabled`. Disabling stops handing out events and revokes the
current token; the subscription, its event types and the events that arrive meanwhile are kept.

**CLI:**
```bash
agentmail webhooks polling update --webhook-id <webhook_id> --enabled=false
```

`PATCH /v0/webhooks/polling/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--webhook-id` | `webhooksWebhookId` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

## Global flags

These flags are available on every command:

| Flag | Description |
|------|-------------|
| `--dry-run` | Print the HTTP request without sending it |
| `--json <JSON\|->` | Supply the request body as JSON (or `-` for stdin) |
| `--params <JSON>` | Merge extra parameters as JSON |
| `--format <json\|table\|yaml\|csv>` | Output format (default: `json`) |
| `--output <PATH>` | Write binary responses to a file |
| `--base-url <URL>` | Override the API base URL |
| `--page-all` | Auto-paginate and stream all results |
| `--page-limit <N>` | Max pages to fetch (default: `10`) |
| `-q, --quiet` | Suppress stdout on success |
| `-h, --help` | Print help |
| `-V, --version` | Print version |

