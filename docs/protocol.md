# Protocol

`agent-wiki` uses a versioned JSON envelope for all CLI and adapter requests.

## Request

Every request includes:

- `version`
- `request_id`
- `command`
- `workspace`
- `payload`

`version` is currently `v1`. `payload` is always a JSON object for the first protocol slice.

## Response

Every response includes:

- `version`
- `request_id`
- `ok`
- `data`
- `error`

Successful responses set `ok` to `true`, populate `data`, and leave `error` as `null`.
Error responses set `ok` to `false`, populate `error`, and leave `data` as `null`.
