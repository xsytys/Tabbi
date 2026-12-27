# Voluntary diagnostic reports

The [privacy notice](../PRIVACY.md) describes the exact fields. The preview is separate from local file export. The Windows maintenance process builds a new fixed message from six booleans. It does not forward arbitrary JSON. The app does not load a destination from profiles, a plugin, an update feed or a web page.

The normal build embeds no target. Only a separately reviewed service build may specify the MSBuild property `TabbiReportTarget` pointing to an external JSON object with `Endpoint` and `PublicKey`. The endpoint must be HTTPS on the default port at `/v1/report/`. The key must be a dedicated 4096-bit RSA public key in base64 DER SubjectPublicKeyInfo format. Keep the matching private key offline and separate from the update signer. The service encrypts the complete message with .NET RSA-OAEP-SHA256. It accepts only a 204 response and follows no redirects. A delivery error can leave receipt uncertain.

## Before deployment

1. Obtain approval of the operator, hosting location, access control, retention, deletion and incident response plan. Publish those details before enabling a target. Review web server and proxy metadata logging. No public receiver is configured.
2. Run the separate Windows `receiver` under a dedicated unprivileged identity with a narrow HTTP.sys URL reservation and valid TLS binding. Supply the HTTPS endpoint and a fresh directory under an account-controlled local NTFS parent. Keep it outside served directories. No private key goes on this listener.
3. Only a 512-byte binary POST is accepted. A file is created with a random name. The receiver has no read route. It stops accepting messages at 4096 files. This is a storage bound, not a retention policy. Configure expiration, traffic limits, monitoring and encrypted offline retrieval separately. Treat submissions as untrusted even after decryption.
4. Test TLS, storage isolation, retention, failures and access with synthetic messages on the intended infrastructure. The local tests in `tests/managed` and `receiver --self-test` use simulated transport and a temporary directory. They do not validate production hosting.

The receiver is a separate source project and is not installed with Tabbi.
