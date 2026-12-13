# Graph Report - axum-proj  (2026-12-13)

## Corpus Check
- 17 files · ~1,911 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 151 nodes · 238 edges · 16 communities
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 6 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `1d33ae57`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- [[_COMMUNITY_Community 0|Community 0]]
- [[_COMMUNITY_Community 1|Community 1]]
- [[_COMMUNITY_Community 2|Community 2]]
- [[_COMMUNITY_Community 3|Community 3]]
- [[_COMMUNITY_Community 4|Community 4]]
- [[_COMMUNITY_Community 5|Community 5]]
- [[_COMMUNITY_Community 6|Community 6]]
- [[_COMMUNITY_Community 7|Community 7]]
- [[_COMMUNITY_Community 8|Community 8]]
- [[_COMMUNITY_Community 9|Community 9]]
- [[_COMMUNITY_Community 10|Community 10]]

## God Nodes (most connected - your core abstractions)
1. `invite_room()` - 12 edges
2. `ws_handler()` - 12 edges
3. `check_pass()` - 11 edges
4. `get_msgs_pages()` - 11 edges
5. `create_room()` - 11 edges
6. `main()` - 10 edges
7. `create_user()` - 10 edges
8. `get_rooms()` - 10 edges
9. `reg()` - 9 edges
10. `login()` - 9 edges

## Surprising Connections (you probably didn't know these)
- `main()` --calls--> `build_auth_router()`  [INFERRED]
  src/main.rs → src/routes/auth_routes.rs
- `main()` --calls--> `build_msg_router()`  [INFERRED]
  src/main.rs → src/routes/messages.rs
- `main()` --calls--> `socket_router()`  [INFERRED]
  src/main.rs → src/routes/socket.rs
- `ws_handler()` --calls--> `is_member()`  [INFERRED]
  src/routes/socket.rs → src/routes/rooms.rs
- `main()` --calls--> `build_room_router()`  [INFERRED]
  src/main.rs → src/routes/rooms.rs

## Import Cycles
- 1-file cycle: `src/main.rs -> src/main.rs`
- 1-file cycle: `src/routes/auth_routes.rs -> src/routes/auth_routes.rs`
- 1-file cycle: `src/routes/messages.rs -> src/routes/messages.rs`
- 1-file cycle: `src/routes/rooms.rs -> src/routes/rooms.rs`
- 1-file cycle: `src/routes/root.rs -> src/routes/root.rs`
- 1-file cycle: `src/routes/socket.rs -> src/routes/socket.rs`
- 1-file cycle: `src/structs/claims.rs -> src/structs/claims.rs`
- 1-file cycle: `src/structs/messages.rs -> src/structs/messages.rs`
- 1-file cycle: `src/structs/rooms.rs -> src/structs/rooms.rs`

## Communities (16 total, 0 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.17
Nodes (24): InvRoom, Query, Rooms, accept_invitation(), AcceptInviteQuery, create_room(), database_error(), get_rooms() (+16 more)

### Community 1 - "Community 1"
Cohesion: 0.15
Nodes (23): LogPayload, RegPayload, build_auth_router(), check_pass(), create_user(), login(), reg(), val_token() (+15 more)

### Community 2 - "Community 2"
Cohesion: 0.15
Nodes (18): Receiver, handle_socket(), socket_router(), ws_handler(), AppState, HeaderMap, Path, PgPool (+10 more)

### Community 3 - "Community 3"
Cohesion: 0.16
Nodes (16): Msg, MsgPageCall, build_msg_router(), get_msgs_pages(), save_msgs(), AppState, Claims, Extension (+8 more)

### Community 4 - "Community 4"
Cohesion: 0.19
Nodes (13): build_room_router(), build_router_root(), get_root(), connect_db(), main(), Box, Error, PgPool (+5 more)

### Community 5 - "Community 5"
Cohesion: 0.38
Nodes (8): Self, String, Uuid, ConnectRoom, GetRooms, InvRoom, Rooms, UserRoom

### Community 6 - "Community 6"
Cohesion: 0.25
Nodes (8): Arc, HashMap, RwLock, PgPool, Sender, String, Uuid, AppState

### Community 7 - "Community 7"
Cohesion: 0.29
Nodes (6): auth_middleware(), Next, Request, Response, Result, StatusCode

### Community 8 - "Community 8"
Cohesion: 0.48
Nodes (6): LogPayload, RegPayload, User, UserPass, String, Uuid

### Community 9 - "Community 9"
Cohesion: 0.47
Nodes (5): Option, String, Uuid, Msg, MsgPageCall

### Community 10 - "Community 10"
Cohesion: 0.67
Nodes (3): String, Uuid, Claims

## Knowledge Gaps
- **47 isolated node(s):** `Request`, `Next`, `Result`, `Response`, `StatusCode` (+42 more)
  These have ≤1 connection - possible missing edges or undocumented components.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `main()` connect `Community 4` to `Community 1`, `Community 2`, `Community 3`?**
  _High betweenness centrality (0.384) - this node is a cross-community bridge._
- **Why does `build_room_router()` connect `Community 4` to `Community 0`?**
  _High betweenness centrality (0.172) - this node is a cross-community bridge._
- **Why does `build_auth_router()` connect `Community 1` to `Community 4`?**
  _High betweenness centrality (0.166) - this node is a cross-community bridge._
- **What connects `Request`, `Next`, `Result` to the rest of the system?**
  _47 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Community 2` be split into smaller, more focused modules?**
  _Cohesion score 0.14619883040935672 - nodes in this community are weakly interconnected._