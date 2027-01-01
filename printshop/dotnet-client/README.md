# .NET process client (Appendix A)

Requires .NET 8 SDK. On Linux, build the pinned Rust or Rattle shop; run
`dotnet run --project printshop/dotnet-client -- /absolute/path/to/shop < printshop/transcripts/lifecycle.txt`.

On Windows use a trusted remote Linux host or VM with the pinned compiler and
shop executable. Configure SSH host keys and authentication outside this client,
then use `dotnet run --project printshop/dotnet-client -- ssh -T user@linux-host /opt/verified/shop`.
Pass stdin through your shell or redirect from a file; this is a single session.
No native Windows Rattle compiler support is implied. The remote executable must
be the same pinned build; independently check its version and digest. The client
preserves stdout, stderr and exit status, limits input to 64 KiB, times out
after 30 seconds and does not automatically retry. Timeout or lost transport
does not establish failure to print. A new process loses all in-memory shop
history; a production deployment needs durable idempotency records and a device
reconciliation API.
