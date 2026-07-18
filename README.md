# Graph Store

Graph Store is a small Rust service that turns JSON event payloads into queryable property graphs with [Raphtory](https://www.raphtory.com/). It periodically reads records from one or more authenticated provider APIs, maps those records to nodes and edges using declarative JSON configuration, persists each graph to disk, and exposes the resulting graphs through Raphtory's GraphQL server.

The included configuration models Stripe-like data such as customers, invoices, subscriptions, charges, refunds, disputes, and payment methods. The mapping layer is generic enough to support other JSON event providers with the same input contract.

## How it works

```text
Provider API
  │  GET ?limit=&offset=&from=&regexp=
  ▼
RPayload pages ──► configured node/edge mappings ──► Raphtory Graph
                                                        │
                                      graph files ◄─────┤
                                                        ▼
                                                  GraphQL API
```

On startup the service:

1. Loads environment variables and the provider configuration.
2. Restores graphs from `app/data/` when saved graph files exist.
3. Fetches provider payloads in pages of 200, beginning at either the last sync time or `2000-01-01` on the first run.
4. Builds nodes and edges and saves each graph as a Raphtory file.
5. Materializes the graphs and starts a GraphQL server.
6. Polls providers every 60 seconds and records `latest_sync_date` in `.env`.

Graphs are isolated by a hex-encoded key derived from the payload's `key` plus the provider username and password. The encoded graph name is an identifier, not encryption.

## Workspace layout

| Path | Purpose |
| --- | --- |
| `app` | Application entry point, synchronization loop, persistence, and GraphQL startup |
| `config` | Provider configuration parsing, Basic Auth, pagination, and ingestion orchestration |
| `storage` | Raphtory graph creation and JSON-to-property-graph mapping |
| `commons` | Shared node/edge models and nested JSON extraction |
| `providers-config.json` | Example provider and graph mapping configuration |
| `querie.schema` | Example GraphQL queries |
| `ci` | Configuration copied into the container image |

## Requirements

- Rust stable with Cargo (the project uses Rust 2021 edition)
- OpenSSL development headers and `pkg-config` for local builds
- A provider endpoint implementing the payload contract below
- Docker, optionally, for the container build

On Debian or Ubuntu, the native build dependencies can be installed with:

```bash
sudo apt install build-essential pkg-config libssl-dev
```

## Configuration

The application requires a `.env` file in its working directory:

```dotenv
PORT=8080
CONFIG_PATH=providers-config.json
RUST_LOG=info
```

`latest_sync_date` is managed by the application and will be added to this file after synchronization. Do not commit `.env` or real provider credentials.

### Provider contract

For every configured node or edge rule, Graph Store sends an authenticated `GET` request to the configured `url` with these query parameters:

| Parameter | Meaning |
| --- | --- |
| `limit` | Page size (currently 200) |
| `offset` | Zero-based page offset |
| `from` | UTC timestamp used for incremental synchronization |
| `regexp` | Provider-side entity selector from the mapping rule |

The endpoint uses HTTP Basic Auth and must return a JSON array shaped like:

```json
[
  {
    "timestamp": "2026-07-17T12:00:00Z",
    "id": "in_123",
    "type": "invoice",
    "user_id": "user_123",
    "payload": "{\"id\":\"in_123\",\"customer\":\"cus_123\"}",
    "key": "tenant_123",
    "event_type": "invoice.updated"
  }
]
```

Note that `payload` is a JSON-encoded **string**, not an embedded JSON object.

### Mapping nodes and edges

`CONFIG_PATH` points to an array of provider definitions. A minimal mapping looks like this:

```json
[
  {
    "url": "https://provider.example/events",
    "auth": {
      "username": "replace-me",
      "password": "replace-me"
    },
    "nodes": [
      {
        "weight": 1,
        "regexp": "customer%",
        "nodes": [{}]
      },
      {
        "weight": 2,
        "regexp": "invoice%",
        "nodes": [{}],
        "edges": [
          {
            "name": "customer-invoice",
            "src": { "target": "self", "field": "customer" },
            "dst": { "target": "self", "field": "id" },
            "weight": 3,
            "should_add_properties": true
          }
        ]
      }
    ],
    "edges": []
  }
]
```

Node rules support:

- `regexp`: selector passed to the provider API.
- `weight`: Raphtory timestamp used when adding the node.
- `nodes`: one or more node projections. By default, the event ID and type are used.
- `target`: optional dot-separated path to a nested JSON object.
- `id`: optional field in the selected object to use as the node ID.
- `type`: optional node type override.
- `edges`: optional edges generated while processing the node payload.

Edge rules define `src` and `dst` endpoints. With `target: "self"`, `field` is read directly from the selected payload. With another target value, that field is treated as a node ID and `field` is read from the matched node's properties. `primary: true` reads the endpoint from the top-level payload when the edge itself targets a nested object. Set `should_add_properties` to attach the selected payload fields to the edge.

See `providers-config.json` for a fuller Stripe-oriented example.

## Run locally

Create `.env`, update the provider URL and credentials in your configuration, then run:

```bash
cargo run -p ai-store
```

The GraphQL service listens on `PORT`. Open `http://localhost:8080` when using the sample port; Raphtory GraphQL's interactive UI is enabled. The exact graph name exposed by the server is the hex-encoded tenant/provider key described above. Saved graph files are written to `app/data/`.

Example queries are available in `querie.schema`. A basic graph lookup follows this form:

```graphql
query GraphEdges($name: String!, $offset: Int, $limit: Int) {
  graph(name: $name) {
    edges {
      page(offset: $offset, limit: $limit) {
        src { name }
        dst { name }
      }
    }
  }
}
```

## Docker

The multi-stage image compiles a static Alpine binary, compresses it with UPX, copies `ci/.env` and `ci/providers-config.json` into the runtime image, and exposes port 8080.

```bash
docker build --network host -t ai-store:0.0.1 .
docker run --rm -p 8080:8080 ai-store:0.0.1
```

The same build is available as `just build-docker`. Review the files under `ci/` before building: secrets copied into an image remain in its layers. Prefer runtime environment variables and a mounted configuration file for production use.

## Development

```bash
cargo fmt --all --check
cargo check --workspace
```

There are currently no automated tests in the workspace.

## Current limitations

- Provider and mapping errors frequently terminate a processing task through `unwrap` or `panic`; configuration should be validated carefully.
- Graph files and the sync cursor are local to a single instance. Container deployments need persistent storage if data must survive replacement.
- The GraphQL graph map is materialized when the server starts. Although polling continues in the background, confirm the refresh behavior required by your deployment; restarting the service rematerializes saved graphs.
- The graph key includes provider credentials, so changing credentials changes the graph name and creates a separate graph namespace.
- Edge endpoints that cannot be resolved currently fall back to an empty node ID.

## License

No license file is currently included. Add one before distributing the project.
