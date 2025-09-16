
This crate contains an api for computing the shortest path between a graph of 2D locations.

The HTTP handler accepts a JSON input for nodes and edges, along with a query point. It computes the distances from the node locations to create a graph of distances for each edge. It sends this data to the shortest path algorithm.

# Usage

A binary is included in this crate for testing the API within a server. The example server can be started `cargo run --bin main-bin`.

This API can be called through a POST request:

```
curl -X POST http://localhost:8080/shortest-path     -H "Content-Type: application/json"     -d '{
    "nodes": [
        {
        "location": "Honolulu",
        "position": [21.315603, -157.858093]
        },
        {
        "location": "Chicago",
        "position": [41.881832, -87.623177]
        },
        {
        "location": "San Francisco",
        "position": [37.773972, -122.431297]
        },
        {
        "location": "Los Angeles",
        "position": [34.052235, -118.243683]
        },
        {
        "location": "Boston",
        "position": [42.361145, -71.057083]
        },
        {
        "location": "New York",
        "position": [40.730610, -73.935242]
        },
        {
        "location": "Atlanta",
        "position": [33.753746, -84.386330]
        },
        {
        "location": "Heathrow London",
        "position": [51.470020, -0.454295]
        }
    ],
    "edges": [
        {
        "source": "Honolulu",
        "destination": "Chicago"
        },
        {
        "source": "Honolulu",
        "destination": "San Francisco"
        },
        {
        "source": "Honolulu",
        "destination": "Los Angeles"
        },
        {
        "source": "Chicago",
        "destination": "Boston"
        },
        {
        "source": "Chicago",
        "destination": "New York"
        },
        {
        "source": "San Francisco",
        "destination": "Boston"
        },
        {
        "source": "San Francisco",
        "destination": "New York"
        },
        {
        "source": "San Francisco",
        "destination": "Atlanta"
        },
        {
        "source": "Los Angeles",
        "destination": "New York"
        },
        {
        "source": "Los Angeles",
        "destination": "Atlanta"
        },
        {
        "source": "Boston",
        "destination": "Heathrow London"
        },
        {
        "source": "New York",
        "destination": "Heathrow London"
        },
        {
        "source": "Atlanta",
        "destination": "Heathrow London"
        }
    ],
    "query": {
        "origin": "Honolulu",
        "destination": "Heathrow London"
    }
}'
```

Output:

```
{"total_distance":13429.0,"ordered_path":["Honolulu","San Francisco","Boston","Heathrow London"],"error":null}
```

For internal integration:

```rust
    let nodes_path = PathBuf::from("tests/data/nodes.json");
    let nodes_bytes = load_data_file(&nodes_path).expect("file loaded");

    let edges_path = PathBuf::from("tests/data/edges.json");
    let edges_bytes = load_data_file(&edges_path).expect("file loaded");

    let query_path = PathBuf::from("tests/data/query.json");
    let query_bytes = load_data_file(&query_path).expect("file loaded");

    // Parse data
    let nodes: Vec<GraphNodeData> = serde_json::from_slice(&nodes_bytes)?;
    let edges: Vec<GraphEdgeData> = serde_json::from_slice(&edges_bytes)?;
    let query: ShortestPathQueryData = serde_json::from_slice(&query_bytes)?;
    
    // Create payload using from_edge_data with haversine distance calculation
    let payload = ShortestPathPayload::from_edge_data(nodes, edges, query)?;

    // Create the solver (repository layer)
    let solver = GoodLpSolver::new();
    
    // Create the service with the solver
    let service = ShortestPathService::new(solver);

    // Run the demo first
    let result = service.get_shortest_path(payload).await?;

    let config = HttpServerConfig {
        host: "0.0.0.0".to_string(),
        port: 8080,
    };
    
    let server = HttpServer::new(service, config);
    
    println!(" Server running at http://0.0.0.0:8080");
    println!(" API Endpoint: POST /shortest-path");
    
    server.start().await
```


# API Design

I took this exercise as an opportunity to upskill using hexagonal architecture. My technical reasoning doing this was: shortest path calculation (like in Google Maps) usually use a database of precomputed segments and locations. It would be useful to decouple the database if and when this project scales-up. This architecture allows for an easier swapping of databases.

This section will confirm some of the learnings in addition to the application's details.

This was my readings for upskilling hexagonal arch:

1. [Hexagonal Arch](https://www.howtocodeit.com/articles/master-hexagonal-architecture-rust)
2. [Rust New Types](https://www.howtocodeit.com/articles/ultimate-guide-rust-newtypes)

The `taho_shortest_path_api` uses a hexagonal architecture that divides the crate into 1) domain 2) adapters and 3) ports.

The `domain` module contains the core business logic for calculating the shortest path. It doesn't contain any specific dependencies related to calculating the shortest path.

The `adapters` module contains the execution specific logic, i.e., the calculate the shortest path. I created a ShortestPathService even though, strictly speaking, it wasn't neccesary for this requirements. Using ShortestPathRepo directory would have worked well. But what this allows for, if this was to be integrated with other service-repos, would be to send notifications, log metric, or execute some other task within the service while calling `get_shortest_path`.

The `ports` module contains an HttpServer abstraction that allows for the creation of an Axum server. 

> HttpServer still seems to be tightly coupled with Axum. Perhaps there should be a trait that decouples these.
> HttpServer still references `GoodLpResult` in `impl From<&GoodLpResult> for ShortestPathResponse`. The fix would be to create a generic struct and covert `GoodLpResult` to `AlgorithmResult` in `impl ShortestPathRepo for GoodLp`.

# Shortest Path Algorithm

A mixed integer-linear optimization algorithm was used to efficiently calculate the shortest path with the `good_lp` crate.

Here is the solver source code (python) that was adapted for this crate:
1. [Mixed Integer Linear Programming Shortest Path Example](https://github.com/mikenehme/gurobi-jupyter-notebooks/blob/master/shortest_path.ipynb)

This algorithm has a binary variable for each edge. It also enforces the directional flow by ensuring all in-between cities are included once as a source and as a destination. It does this with another binary variable. The origin city only has an outflow, and the destination city only has an inflow.

# Tests

There is a layered test stratey:

1) The shortest path algorithm is calculated with a precomputed graph in this:

```
cargo test --test shortest_path
```

2) The node-edge distance calculation is verified to match the graph in this:

```
cargo test --test node_edge_to_graph
```

# AI Queries & Workflow strategy

My strategy for this exercise was to start with build core data structures like `ShortestPathPayload` and building out the algorithm for shortest path calculation. I then built out the hexagonal architecture and the http server around this logic.

I wasn't exactly sure how to include my AI queries in version control. Perhap using GitHub Issues?

Query 1:
> In src/lib.rs I want to create RoutePathParseError, QueryParseError an error variant if the data cannot be parsed for graph_bytes.
> 
> Also, I want to create OriginNotInGraph and DestinationNotInGraph for if the Origin and Destinations are not in the list in the graph
>
> Check if origin and destination is in the list of GraphRouteData. Only check if origin is in the list of sources, and destination in the list of destinations.
>
> In ShortestPath::new, I want to return Result<Self, ShortestPathError>
  
Query 2:
> Here are some minor changes to the code:
> 1) rename GoodLP to GoodLp
> 2) I want GoodLpCreateError to handle OriginNotInGraph and DestinationNotInGraph
> 3) Return Result<Self, GoodLPCreateError> from new
> 4) I want GoodLpSolveError also
> 5) You can create an enum GoodLpError

Query 3:
> 1) create {HttpServer, HttpServerConfig}  that wraps around a AxumServer struct
> 2) the AxumServer struct should have a constructor and an impl trait that follows hexagonal arch  
> 3) put this logic in a folder called inbound/http  
> 4) use an axum server
> 5) make sure HttpServer takes in ShortestPathService    

Query 4:
> can you create a test module that does the samething as the main.rs does currently?

> This is the expected result for the test data:
> GoodLpResult { total_distance: 177.0, ordered_path: ["Honolulu", "Los Angeles", "New York", "Heathrow London"], edges: 
> [PathEdge { from: "Honolulu", to: "Los Angeles", distance: 68 }, PathEdge { from: "Los Angeles", to: "New York", distance: 44 }, PathEdge { from: "New York", to: "Heathrow London", distance: 65 }] }

There were other AI queries not listed here like for creating `tests` and `adapters/distance.rs`. The boilerplate for the Axum server was also initially generated with AI and then adapted as needed.

# Commits

commit 32ca6fae82a49ee12813931d83e739e4aa89ded8 (HEAD -> shortest_path, origin/shortest_path)
Author: unknown <rohankotwani@gmail.com>
Date:   Mon Sep 1 14:39:40 2025 -0400

    allow for route distances to be calculated from 2D edges, code clean up

commit 0b0012e4b943b3b4cbfb38d7e9ef509448c0d25d
Author: unknown <rohankotwani@gmail.com>
Date:   Sun Aug 31 19:15:09 2025 -0400

    modify main-bin to start the http server, keep the demo code for now

commit e2f2e874c73b8385ee39b4007edfca2b291d2875
Author: unknown <rohankotwani@gmail.com>
Date:   Sun Aug 31 18:31:39 2025 -0400

    add hexagonal arch with http server, add tests, and empty src folder at top lvl directory

commit 55e651e40c739982a51b4acd6b8cdb4468be2ea9
Author: unknown <rohankotwani@gmail.com>
Date:   Sat Aug 30 21:11:16 2025 -0400

    add mixed integer linear solver adapter

commit 82fdefbb3c632480895ba4794ed82e442a54d06e
Author: unknown <rohankotwani@gmail.com>
Date:   Sat Aug 30 20:36:20 2025 -0400

    commit initial data structure and project boilerplate