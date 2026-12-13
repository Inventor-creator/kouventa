# Axum terminal chat

Ratatui frontend for `../axum-proj`. Message history sits above a fixed bottom
chatbox. Messages are shown when broadcast back by the server.

Start the server in one terminal (configure its separate `DATABASE_URL` and
`SECRET` in `axum-proj/.env` or the environment first):

```sh
cd axum-proj
cargo run
```

Start a client in another terminal, from the repository root:

```sh
cd rust-client-socket
cp .env.example .env
cargo run
```

The frontend's `.env` contains only:

```dotenv
SERVER_URL=http://127.0.0.1:3000
```

`.env` is loaded **only from the process's current working directory**, not
from the executable's directory or parent directories. An already-set
`SERVER_URL` environment variable overrides `.env`; an optional URL argument
overrides both. Without either, the client defaults to
`http://127.0.0.1:3000`. For example:

```sh
SERVER_URL=http://127.0.0.1:4000 cargo run
cargo run -- http://127.0.0.1:4000
```

To install and run the CLI from anywhere, from the repository root:

```sh
cargo install --path rust-client-socket
mkdir -p "$HOME/.config/axum-chat"
cp rust-client-socket/.env.example "$HOME/.config/axum-chat/.env"
cd "$HOME/.config/axum-chat"
rust-server-socket
```

Change `SERVER_URL` in that directory's `.env` if the backend is elsewhere.
Never copy the backend's `.env` into the frontend: the frontend needs no
database credentials or signing key.

Log in with an existing account, or press Ctrl-R to switch to registration.
Tab moves between fields; Enter submits. Registration requires a matching
password confirmation. Authentication opens **My chatrooms**. Use Up/Down
(or J/K) to choose a room, Enter to open it, `/` to search loaded rooms,
R to refresh, or Ctrl-L to log out. Search is local; Ctrl-U clears it and
restores the full list. Enter or Esc finishes text entry without clearing it.
The right side of the room-list header shows pending invites. Press **I**
(or choose **Pending invites** in the action menu) to open them. Use Up/Down
to select and Enter to accept. On success the client reloads both available
chatrooms and pending invites; Esc returns to the updated room list.
R refreshes the pending list, and R on My chatrooms refreshes rooms and invites.
An empty room list means you need to accept an invitation or be invited first.

From **My chatrooms**, press **C** or select **Create chatroom** in the action
menu. Enter a name and press Enter to create it; Esc returns to the list.
On success you return to the refreshed chatroom list as the room's creator.
The request uses `POST /router/create_room/{room_name}` with the name encoded
as one URL segment, the raw JWT in `Authorization`, and no request body.
The JSON response contains the created room's `id` and `name`.

Inside a chat you created, press **Ctrl+N** or open
**Ctrl+: / Ctrl-P → Invite someone**. Enter a username
and press Enter to send an invite to the active room. Esc returns to the chat
without changing the chat draft or closing the socket. Only room creators
have invite permission; the backend enforces that, and a forbidden response
is displayed on the form. Ordinary members cannot open or submit this form,
and the action and shortcut hint are hidden when creator permission is unknown.
The backend's rooms response contains only `id` and `name`, not permissions,
so the frontend can currently recognize creators only for rooms they created
during this login session. Inviting to older owned rooms requires the backend
to expose the authenticated user's permission (or an invite capability).

Press **Ctrl+:** on any screen to open the action menu; **Ctrl-P** is a
fallback for terminals that cannot report Ctrl+:. Some terminals report
Ctrl+: as Ctrl+;, which is also accepted. Plain `:` still types normally.
Use Up/Down and Enter to choose an action, Esc to dismiss, or the same
shortcut to toggle the menu. The menu does not change a form or chat draft
until you choose an action, and incoming messages continue to arrive.
Returning to the chatroom list does not leave the room or remove membership.

In chat, use Enter to send, Backspace to edit, Ctrl+U / Ctrl+D to scroll
up/down half the visible chat area (also available in the action menu),
PgUp/PgDn to scroll five lines, End to
return to the latest message, Esc to go back to My chatrooms, Ctrl-R to retry
a failed connection, Ctrl-L to log out, and Ctrl-C to exit. The client
reconnects every three seconds when offline and keeps unsent drafts.
An expired session returns to login. Messages appear only when broadcast back
by the server; sending a frame is not a persistence acknowledgment. Loaded
history is cached per room until logout. While reading scrollback, incoming messages keep the
current viewport steady; reaching the bottom resumes live following.
While reading scrollback, a `↓ N unread messages` indicator appears above the
composer for incoming messages from other users. Ctrl+D, PgDn, End, or the
menu's Scroll down action clears it when reaching the bottom. Pagination and
your own messages do not increment it. The indicator does not reduce the
visible history area. Counts are cleared on returning to the room list.
Live messages have no IDs, so duplicate live deliveries cannot be distinguished
from legitimate repeated messages; each received chat frame counts separately.

Opening a room fetches `GET /router/get_msgs_page` with the raw JWT in
`Authorization` and a JSON body containing `which_page`, `chatroom_id`,
`user_id`, and `cursor`. The first cursor is null; older pages use the oldest
message ID from the last successful page. The backend currently ignores
`which_page` and `user_id`, but the client includes both required fields.
Responses contain up to 50 messages, newest first. The TUI displays them
oldest first as `username: content`, using the response's `username` field.
Scrolling to the top requests another page, one at a time, without shifting
the current viewport. A short/empty page stops pagination; failures preserve
the cursor and can be retried with Ctrl+U at the top.
History is deduplicated by message ID. Live broadcasts still contain only
`username: message`, without IDs: an overlapping live/history message can
appear twice. Matching by text would incorrectly discard legitimate repeated
messages, so the client does not do that.

The client posts JSON `{ "username": "...", "password": "..." }` to
`/auth/login` or `/auth/register`. Both return a plain-text raw JWT (valid for
one hour), which the client sends in the WebSocket `Authorization` header at
`/router/connect_to_room/{room_id}` using the selected room UUID.
`GET /router/get_rooms` has no body and returns a JSON
array of `{ "id": "<UUID>", "name": "..." }`. The client sends the same raw
JWT in the `Authorization` header. Middleware validates the token, but the
room-list handler uses its validated claims to select the current user's rooms.
`GET /router/get_pending_invites` returns the same room-array shape.
`POST /router/accept_invite?room_id=<UUID>` has no body, and
`POST /router/invite_to_room` accepts JSON `{ "room_id": "<UUID>", "username": "..." }`.
Successful acceptance and invitation responses have empty bodies.
All these endpoints use the raw JWT in `Authorization`. The token and
password remain in process memory only; returning to the room list closes
the socket without logging out. The backend
requires `DATABASE_URL` (PostgreSQL with `users` and `users_passes` tables)
and `SECRET` in `axum-proj/.env` or the environment. Set `SECRET` explicitly:
token validation requires it. Use HTTPS for remote servers.
