/// @action serveSys
/// @brief Serve the bridge’s prepared queries and application files. Private fields use the visitor of the app’s own host. Forwarded requests receive the public view.
/// @param request HTTP request including the original host, path, method, headers and body.
/// @param socket Optional socket identifier supplied by the HTTP server. Unused on this route.
/// @param user Optional account authenticated by the HTTP server for this request.
/// @auth Only the native HTTP server can call this action.
/// @return The HTTP response for a recognized path, or no reply otherwise.
fn serveSys() {}
