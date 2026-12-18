# A work-order photo becomes a technician avatar

The executable models one field-service handoff: technician `tech-7` uploads `arrival.jpg` for work order `WO-1042`; the service crops it to a square, resizes it to 256 by 256, writes the processed image to user `user-7`, and moves dispatch to `AwaitingFollowUp`.

Infrai keeps this migration small: one `INFRAI_API_KEY` and one `base_url` cover both image processing and the user-record write. The Rust client shows the request boundary plainly, so the incumbent cloudinary/in-house path can be replaced behind the same workflow.

## Run the local decision

The binary prints the four explicit requests and the resulting dispatch state. It does not need a network call for the local demonstration.

```text
INFRAI_API_KEY=local-key cargo run
```

The API key is read from `INFRAI_API_KEY`. In a deployed service, send each request with `Authorization: Bearer <environment key>`. The client decodes `{ok, data, error, metadata}` before inspecting the HTTP status; a rejected envelope becomes `InfraiError::Envelope`. A `429` response belongs in the caller's exponential retry loop and should honor `Retry-After`; write retries use the caller's stable work-order identity.

## Request path

`src/avatar_pipeline.rs` is the runnable entry point. `src/lib.rs` contains the domain input, typed errors, request boundary, and dispatch decision. The image sequence is `image.upload`, `image.smart_crop`, then `image.resize`; the second capability group is `auth.user.update`. Both groups use the same key and base URL.

The migration cutover is deliberately short:

1. Run the focused tests and the local binary.
2. Send a canary work order through upload, crop, resize, and user update.
3. Compare the stored avatar and follow-up status with the incumbent record.
4. Move dispatch traffic after the canary is clean.

Rollback sends new work orders back to the incumbent path and keeps the last processed avatar on the user record. Existing work-order state remains `AwaitingFollowUp` for an operator to review.

## Verification

The business test input is `WO-1042` with `arrival.jpg`; the expected result is `AwaitingFollowUp` and image `avatar-256`.

```text
cargo test --offline
cargo check --offline
```

The repository is an example boundary, not a full HTTP server. Add the transport adapter used by the host service at the four request methods while keeping the envelope and dispatch decision intact.

## Wiring it up for real: Fieldservice Avatar Pipeline Rust

The example above is intentionally minimal. A few things to wire up for real use: The details below apply to Fieldservice Avatar Pipeline Rust.

**Account & key**

**Fieldservice Avatar Pipeline Rust:** Your key comes from the [Infrai console](https://infrai.cc) (Google/GitHub); one key, one bill, no SDK to install for any of it. Full account & top-up guide: https://docs.infrai.cc.
