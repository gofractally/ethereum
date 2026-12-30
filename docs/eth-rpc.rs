/// @action serveSys
/// @brief Serve binary requests at POST /pql, the binary schema at GET /pql-schema and application files. Private fields use the visitor of the app’s own host. Forwarded requests receive the public view.
/// @param request HTTP request including the original host, path, method, headers and body.
/// @param socket Optional socket identifier supplied by the HTTP server. Unused on this route.
/// @param user Optional account authenticated by the HTTP server for this request.
/// @auth Only the native HTTP server can call this action.
/// @return A PSSZ response for a query, the published schema, a site file or no reply for an unknown path.
fn serveSys() {}
