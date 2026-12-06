# Privacy

The product is designed for local use without a required account, telemetry, advertisements, or mandatory AI. User questions and reading history are intended to remain in a local SQLite database. The foundation shell does not collect or store user data.

Before release, document database location, backup/export and deletion behavior, and any optional network/AI flows. AI integrations must be opt-in, explain what data leaves the device, and remain separate from the offline reading path.

The current shell uses system font stacks and makes no runtime network requests.
