//! What the server's tests share: a client that runs `rubycritic-lsp` and
//! talks to it over stdio, the rating lens's title read back into its
//! parts, and temporary directories.

#![allow(dead_code)]

use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};

use lsp_server::{Message, Notification, Request, RequestId, Response, ResponseError};
use lsp_types::notification::{
    Exit, Initialized, Notification as _, PublishDiagnostics, ShowMessage,
};
use lsp_types::request::{CodeLensRequest, Initialize, Shutdown};
use lsp_types::{
    ClientCapabilities, CodeLensParams, CodeLensWorkspaceClientCapabilities, Diagnostic,
    InitializeParams, InitializedParams, PublishDiagnosticsParams, ShowMessageParams,
    TextDocumentIdentifier, Uri, WorkspaceClientCapabilities, WorkspaceFolder,
};

/// `rubycritic-lsp` started on a workspace, past `initialize`.
pub struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_request_id: i32,
    /// The server's notifications not taken yet, in the order received.
    notifications: Vec<Notification>,
    /// The methods of the requests the server sent, which the client
    /// answered with `null`, not taken yet.
    server_requests: Vec<String>,
}

impl Client {
    /// Starts the server from another directory than `root`, so the server
    /// has to change to `root` itself, and initializes it with `root` as
    /// the only workspace folder. `code_lens_refresh` is the client's
    /// `workspace.codeLens.refreshSupport`.
    pub fn start(root: &Path, code_lens_refresh: bool) -> Client {
        let mut client = Client::spawn();
        client.request::<Initialize>(initialize_params(root, code_lens_refresh));
        client.notify::<Initialized>(InitializedParams {});
        client
    }

    /// Starts the server as `start` does and returns the message of the
    /// `initialize` request's error, then how the server exited.
    pub fn initialize_error(root: &Path) -> (String, ExitStatus) {
        let mut client = Client::spawn();
        let error = client
            .request_result::<Initialize>(initialize_params(root, false))
            .expect_err("initialize fails");
        drop(client.stdin);
        (error.message, client.child.wait().unwrap())
    }

    fn spawn() -> Client {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rubycritic-lsp"))
            .current_dir(std::env::temp_dir())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("rubycritic-lsp starts");
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        Client {
            child,
            stdin,
            stdout,
            next_request_id: 0,
            notifications: Vec::new(),
            server_requests: Vec::new(),
        }
    }

    pub fn notify<N: lsp_types::notification::Notification>(&mut self, params: N::Params) {
        self.send(Message::Notification(Notification::new(
            N::METHOD.to_string(),
            params,
        )));
    }

    /// Sends the request and reads messages until its response. The server
    /// handles messages in order, so the notifications sent before have
    /// been handled by then.
    pub fn request<R: lsp_types::request::Request>(&mut self, params: R::Params) -> R::Result {
        self.request_result::<R>(params)
            .unwrap_or_else(|error| panic!("{} failed: {}", R::METHOD, error.message))
    }

    /// `request`, with the response's error returned rather than a panic.
    pub fn request_result<R: lsp_types::request::Request>(
        &mut self,
        params: R::Params,
    ) -> Result<R::Result, ResponseError> {
        self.next_request_id += 1;
        let id = RequestId::from(self.next_request_id);
        self.send(Message::Request(Request::new(
            id.clone(),
            R::METHOD.to_string(),
            params,
        )));
        loop {
            match self.receive() {
                Message::Response(response) if response.id == id => {
                    return response
                        .response_result
                        .map(|result| serde_json::from_value(result).unwrap());
                }
                Message::Response(response) => panic!("a response to no request: {response:?}"),
                Message::Notification(notification) => self.notifications.push(notification),
                Message::Request(request) => {
                    self.send(Message::Response(Response::new_ok(request.id, ())));
                    self.server_requests.push(request.method);
                }
            }
        }
    }

    /// The title of the buffer's only code lens, `None` when it has none.
    pub fn rating_lens_title(&mut self, uri: &Uri) -> Option<String> {
        let params = CodeLensParams {
            text_document: TextDocumentIdentifier { uri: uri.clone() },
            work_done_progress_params: Default::default(),
            partial_result_params: Default::default(),
        };
        let lenses = self.request::<CodeLensRequest>(params).unwrap_or_default();
        assert!(lenses.len() <= 1, "more than one lens: {lenses:?}");
        lenses
            .into_iter()
            .next()
            .map(|lens| lens.command.expect("the lens has a title").title)
    }

    /// The `textDocument/publishDiagnostics` received since the last call,
    /// in order.
    pub fn take_published_diagnostics(&mut self) -> Vec<PublishDiagnosticsParams> {
        self.notifications
            .drain(..)
            .filter(|notification| notification.method == PublishDiagnostics::METHOD)
            .map(|notification| serde_json::from_value(notification.params).unwrap())
            .collect()
    }

    /// The messages of the `window/showMessage` received since the last
    /// call, in order. Takes every notification, as
    /// `take_published_diagnostics` does.
    pub fn take_shown_messages(&mut self) -> Vec<String> {
        self.notifications
            .drain(..)
            .filter(|notification| notification.method == ShowMessage::METHOD)
            .map(|notification| {
                serde_json::from_value::<ShowMessageParams>(notification.params)
                    .unwrap()
                    .message
            })
            .collect()
    }

    /// The methods of the requests the server sent since the last call.
    pub fn take_server_requests(&mut self) -> Vec<String> {
        std::mem::take(&mut self.server_requests)
    }

    /// `shutdown` then `exit`; returns how the server exited.
    pub fn shutdown(mut self) -> ExitStatus {
        self.request::<Shutdown>(());
        self.notify::<Exit>(());
        drop(self.stdin);
        self.child.wait().unwrap()
    }

    fn send(&mut self, message: Message) {
        message.write(&mut self.stdin).unwrap();
        self.stdin.flush().unwrap();
    }

    fn receive(&mut self) -> Message {
        Message::read(&mut self.stdout)
            .unwrap()
            .expect("the server sent a message before closing stdout")
    }
}

fn initialize_params(root: &Path, code_lens_refresh: bool) -> InitializeParams {
    InitializeParams {
        workspace_folders: Some(vec![WorkspaceFolder {
            uri: uri(root),
            name: "workspace".to_string(),
        }]),
        capabilities: ClientCapabilities {
            workspace: Some(WorkspaceClientCapabilities {
                code_lens: Some(CodeLensWorkspaceClientCapabilities {
                    refresh_support: Some(code_lens_refresh),
                }),
                ..WorkspaceClientCapabilities::default()
            }),
            ..ClientCapabilities::default()
        },
        ..InitializeParams::default()
    }
}

/// The last diagnostics published for `uri` in `published`.
pub fn last_diagnostics_for<'a>(
    published: &'a [PublishDiagnosticsParams],
    uri: &Uri,
) -> Option<&'a [Diagnostic]> {
    published
        .iter()
        .rev()
        .find(|params| params.uri == *uri)
        .map(|params| params.diagnostics.as_slice())
}

/// The `file:` URI of an absolute path made only of characters a URI
/// takes as they are, as the temporary directories here are.
pub fn uri(path: &Path) -> Uri {
    format!("file://{}", path.display()).parse().unwrap()
}

/// The parts of a rating lens's title,
/// `Rating: C  (cost 5.84, complexity 96.0, duplication 50)`.
#[derive(Debug, PartialEq)]
pub struct RatingLens {
    pub rating: String,
    pub cost: f64,
    pub complexity: f64,
    pub duplication: i64,
}

impl RatingLens {
    pub fn parse(title: &str) -> RatingLens {
        Self::parts(title).unwrap_or_else(|| panic!("not a rating lens title: {title}"))
    }

    fn parts(title: &str) -> Option<RatingLens> {
        let (rating, rest) = title.strip_prefix("Rating: ")?.split_once("  (")?;
        let parts: Vec<&str> = rest.strip_suffix(')')?.split(", ").collect();
        let [cost, complexity, duplication] = parts.as_slice() else {
            return None;
        };
        Some(RatingLens {
            rating: rating.to_string(),
            cost: cost.strip_prefix("cost ")?.parse().ok()?,
            complexity: complexity.strip_prefix("complexity ")?.parse().ok()?,
            duplication: duplication.strip_prefix("duplication ")?.parse().ok()?,
        })
    }
}

/// A new empty directory under the system's temporary directory, removed
/// when dropped.
pub struct TempDir {
    pub path: PathBuf,
}

impl TempDir {
    pub fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("rubycritic-lsp-{name}-{}", std::process::id()));
        if path.exists() {
            std::fs::remove_dir_all(&path).unwrap();
        }
        std::fs::create_dir_all(&path).unwrap();
        TempDir {
            path: path.canonicalize().unwrap(),
        }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.path).ok();
    }
}
