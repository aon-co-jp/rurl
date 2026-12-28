# rurl

Validate absolute HTTPS URLs with url 2.5.9 or later. `Endpoint::new` takes a trusted origin. `check` matches the canonical host and port and rejects credentials and fragments. Limit input and normalized output to 4096 bytes. Recheck redirects. DNS and network access controls are separate.

`cargo test --locked`
