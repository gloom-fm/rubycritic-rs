//! The server's state and the messages it handles.

use std::collections::HashMap;
use std::error::Error;
use std::path::{Path, PathBuf};

use lsp_server::{Connection, ErrorCode, Message, Notification, Request, RequestId, Response};
use lsp_types::notification::{
    DidChangeTextDocument, DidCloseTextDocument, DidOpenTextDocument, DidSaveTextDocument,
    Notification as _, PublishDiagnostics, ShowMessage,
};
use lsp_types::request::{
    CodeActionRequest, CodeLensRefresh, CodeLensRequest, HoverRequest, Request as _,
};
use lsp_types::{
    CodeActionOrCommand, CodeActionParams, CodeActionProviderCapability, CodeLens, CodeLensOptions,
    CodeLensParams, DidChangeTextDocumentParams, DidCloseTextDocumentParams,
    DidOpenTextDocumentParams, DidSaveTextDocumentParams, Hover, HoverParams,
    HoverProviderCapability, InitializeParams, InitializeResult, MessageType,
    PublishDiagnosticsParams, SaveOptions, ServerCapabilities, ServerInfo, ShowMessageParams,
    TextDocumentSyncCapability, TextDocumentSyncKind, TextDocumentSyncOptions,
    TextDocumentSyncSaveOptions, Uri,
};
use rubycritic_core::buffer_analysis::BufferAnalyser;
use rubycritic_core::cli::{file, options};
use rubycritic_core::configuration::Configuration;
use rubycritic_core::core::AnalysedModule;
use rubycritic_core::ruby_file::cleanpath;
use rubycritic_core::workspace_flay::WorkspaceFlay;

use crate::{code_action, code_lens, diagnostics, file_uri, hover};

pub type BoxError = Box<dyn Error + Send + Sync>;

/// Answers `initialize`, then handles messages until `shutdown`. A
/// `Configuration`, `BufferAnalyser` or `WorkspaceFlay` that cannot be
/// built is the
/// `initialize` request's error.
pub fn run(connection: Connection) -> Result<(), BoxError> {
    let (id, params) = connection.initialize_start()?;
    let params: InitializeParams = serde_json::from_value(params)?;
    let mut server = match Server::new(&params) {
        Ok(server) => server,
        Err(error) => {
            let response =
                Response::new_err(id, ErrorCode::RequestFailed as i32, error.to_string());
            connection.sender.send(Message::Response(response))?;
            return Err(error);
        }
    };
    connection.initialize_finish(id, serde_json::to_value(initialize_result())?)?;
    server.main_loop(&connection)
}

/// An open buffer: its text as of the last `didOpen` or `didChange`, and
/// the module from the last text that parsed.
struct Buffer {
    /// The path `SourceLocator` would give the file: relative to the
    /// workspace root and cleaned.
    path: String,
    version: i32,
    text: String,
    analysed_module: Option<AnalysedModule>,
}

struct Server {
    /// The workspace root, which is also the current directory.
    root: PathBuf,
    buffer_analyser: BufferAnalyser,
    /// Flay across the workspace's files as of the last save.
    workspace_flay: WorkspaceFlay,
    /// The open buffers by URI.
    buffers: HashMap<String, Buffer>,
    /// Whether the client accepts `workspace/codeLens/refresh`.
    code_lens_refresh_support: bool,
    next_request_id: i32,
}

impl Server {
    /// Changes to the workspace root, since `.rubycritic.yml`, `.reek.yml`
    /// and `.ruby-version` are read from the current directory, then loads
    /// the configuration as `rubycritic` with no arguments would (with the
    /// smells `.rubycritic.yml` turns off, see `smell_settings`), and runs
    /// Flay over the configured paths. An unknown smell name in
    /// `.rubycritic.yml` is an error, so `initialize` fails.
    fn new(params: &InitializeParams) -> Result<Self, BoxError> {
        let root = workspace_root(params)?;
        std::env::set_current_dir(&root)?;
        let options = options::parse(Vec::new(), false, Path::new(file::FILENAME))?;
        let configuration = Configuration::set(&options, &root)?;
        let code_lens_refresh_support = params
            .capabilities
            .workspace
            .as_ref()
            .and_then(|workspace| workspace.code_lens.as_ref())
            .and_then(|code_lens| code_lens.refresh_support)
            == Some(true);
        Ok(Server {
            root,
            buffer_analyser: BufferAnalyser::new(&configuration)?,
            workspace_flay: WorkspaceFlay::new(&configuration)?,
            buffers: HashMap::new(),
            code_lens_refresh_support,
            next_request_id: 0,
        })
    }

    fn main_loop(&mut self, connection: &Connection) -> Result<(), BoxError> {
        for message in &connection.receiver {
            match message {
                Message::Request(request) => {
                    if connection.handle_shutdown(&request)? {
                        return Ok(());
                    }
                    self.handle_request(connection, request)?;
                }
                Message::Notification(notification) => {
                    self.handle_notification(connection, notification)?
                }
                // The client's replies to `workspace/codeLens/refresh`.
                Message::Response(_) => {}
            }
        }
        Ok(())
    }

    /// `textDocument/codeLens` answers the rating lens of the buffer's last
    /// module, or no lenses before a text of the buffer has parsed.
    /// `textDocument/hover` answers the documentation of the smells in the
    /// buffer's last module whose diagnostics are on the hovered line, or
    /// `null` when there are none. `textDocument/codeAction` answers a
    /// side-comment quick fix per smell on the requested lines. Any other
    /// request is `MethodNotFound`.
    fn handle_request(&self, connection: &Connection, request: Request) -> Result<(), BoxError> {
        let response = match request.method.as_str() {
            CodeLensRequest::METHOD => {
                let params: CodeLensParams = serde_json::from_value(request.params)?;
                let lenses: Vec<CodeLens> = self
                    .buffers
                    .get(params.text_document.uri.as_str())
                    .and_then(|buffer| buffer.analysed_module.as_ref())
                    .map(code_lens::rating_lens)
                    .into_iter()
                    .collect();
                Response::new_ok(request.id, lenses)
            }
            HoverRequest::METHOD => {
                let params: HoverParams = serde_json::from_value(request.params)?;
                let position = params.text_document_position_params;
                let hover: Option<Hover> = self
                    .buffers
                    .get(position.text_document.uri.as_str())
                    .and_then(|buffer| buffer.analysed_module.as_ref())
                    .and_then(|analysed_module| {
                        hover::hover(analysed_module, position.position.line)
                    });
                Response::new_ok(request.id, hover)
            }
            CodeActionRequest::METHOD => {
                let params: CodeActionParams = serde_json::from_value(request.params)?;
                let uri = params.text_document.uri.clone();
                let actions: Vec<CodeActionOrCommand> = self
                    .buffers
                    .get(uri.as_str())
                    .and_then(|buffer| {
                        buffer
                            .analysed_module
                            .as_ref()
                            .map(|module| (buffer, module))
                    })
                    .map(|(buffer, analysed_module)| {
                        code_action::actions(
                            analysed_module,
                            &buffer.text,
                            &self.root,
                            &uri,
                            params.range,
                        )
                    })
                    .unwrap_or_default();
                Response::new_ok(request.id, actions)
            }
            method => Response::new_err(
                request.id,
                ErrorCode::MethodNotFound as i32,
                format!("unhandled method {method}"),
            ),
        };
        connection.sender.send(Message::Response(response))?;
        Ok(())
    }

    fn handle_notification(
        &mut self,
        connection: &Connection,
        notification: Notification,
    ) -> Result<(), BoxError> {
        match notification.method.as_str() {
            DidOpenTextDocument::METHOD => {
                let params: DidOpenTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                let document = params.text_document;
                let buffer = Buffer {
                    path: self.source_path(&document.uri)?,
                    version: document.version,
                    text: document.text,
                    analysed_module: None,
                };
                let uri = document.uri.as_str().to_string();
                self.buffers.insert(uri.clone(), buffer);
                self.analyse_and_publish(connection, &uri)?;
                self.refresh_code_lenses(connection)
            }
            DidChangeTextDocument::METHOD => {
                let params: DidChangeTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                let uri = params.text_document.uri.as_str().to_string();
                let buffer = self
                    .buffers
                    .get_mut(&uri)
                    .ok_or_else(|| format!("didChange for {uri}, which is not open"))?;
                // With `TextDocumentSyncKind::FULL`, each change is the whole text.
                if let Some(change) = params.content_changes.into_iter().last() {
                    buffer.text = change.text;
                }
                buffer.version = params.text_document.version;
                self.analyse_and_publish(connection, &uri)?;
                self.refresh_code_lenses(connection)
            }
            DidSaveTextDocument::METHOD => {
                let params: DidSaveTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                self.flay_after_save(connection, &params.text_document.uri)
            }
            DidCloseTextDocument::METHOD => {
                let params: DidCloseTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                self.buffers.remove(params.text_document.uri.as_str());
                publish_diagnostics(connection, params.text_document.uri, Vec::new(), None)
            }
            _ => Ok(()),
        }
    }

    /// The path `SourceLocator` gives the file at `uri`: relative to the
    /// workspace root when it is under it, absolute otherwise.
    fn source_path(&self, uri: &Uri) -> Result<String, BoxError> {
        let path =
            file_uri::to_path(uri).ok_or_else(|| format!("{} is not a file URI", uri.as_str()))?;
        let path = path.strip_prefix(&self.root).unwrap_or(&path);
        Ok(cleanpath(&path.to_string_lossy()))
    }

    /// Runs Flay again with the saved file read from disk, then analyses
    /// and publishes every open buffer whose Flay smells or duplication
    /// changed. An error from Flay is shown to the user.
    fn flay_after_save(&mut self, connection: &Connection, uri: &Uri) -> Result<(), BoxError> {
        let path = self.source_path(uri)?;
        let changed_paths = match self.workspace_flay.save(&path) {
            Ok(changed_paths) => changed_paths,
            Err(error) => {
                return show_error(connection, &format!("rubycritic-lsp: {path}: {error}"))
            }
        };
        let uris: Vec<String> = self
            .buffers
            .iter()
            .filter(|(_, buffer)| changed_paths.contains(&buffer.path))
            .map(|(uri, _)| uri.clone())
            .collect();
        if uris.is_empty() {
            return Ok(());
        }
        for uri in &uris {
            self.analyse_and_publish(connection, uri)?;
        }
        self.refresh_code_lenses(connection)
    }

    /// Analyses the buffer's text and publishes its diagnostics, without
    /// the smells `.rubycritic.yml` or the `# rubycritic:disable` comments
    /// in the text turn off, so a comment takes effect before the file is
    /// saved. When the text does not parse, or `AllSmells: Exclude` lists
    /// the file, the last diagnostics and module stay. An error from the
    /// analysis, such as an unknown smell name in a comment, is shown to
    /// the user.
    fn analyse_and_publish(&mut self, connection: &Connection, uri: &str) -> Result<(), BoxError> {
        let buffer = self.buffers.get_mut(uri).expect("the buffer is open");
        let flay_result = self.workspace_flay.result(&buffer.path);
        match self
            .buffer_analyser
            .analyse(&buffer.path, buffer.text.as_bytes(), flay_result)
        {
            Ok(Some(analysed_module)) => buffer.analysed_module = Some(analysed_module),
            Ok(None) => return Ok(()),
            Err(error) => {
                return show_error(
                    connection,
                    &format!("rubycritic-lsp: {}: {error}", buffer.path),
                )
            }
        }
        let analysed_module = buffer.analysed_module.as_ref().expect("set above");
        let diagnostics = diagnostics::diagnostics(analysed_module, &buffer.text, &self.root);
        publish_diagnostics(connection, uri.parse()?, diagnostics, Some(buffer.version))
    }

    fn refresh_code_lenses(&mut self, connection: &Connection) -> Result<(), BoxError> {
        if !self.code_lens_refresh_support {
            return Ok(());
        }
        self.next_request_id += 1;
        let request = Request::new(
            RequestId::from(self.next_request_id),
            CodeLensRefresh::METHOD.to_string(),
            (),
        );
        connection.sender.send(Message::Request(request))?;
        Ok(())
    }
}

/// The first workspace folder, else the deprecated `rootUri`, else the
/// current directory (Neovim sends neither when no root marker is found).
fn workspace_root(params: &InitializeParams) -> Result<PathBuf, BoxError> {
    #[allow(deprecated)]
    let uri = params
        .workspace_folders
        .as_ref()
        .and_then(|folders| folders.first())
        .map(|folder| &folder.uri)
        .or(params.root_uri.as_ref());
    match uri {
        Some(uri) => {
            Ok(file_uri::to_path(uri)
                .ok_or_else(|| format!("{} is not a file URI", uri.as_str()))?)
        }
        None => Ok(std::env::current_dir()?),
    }
}

fn initialize_result() -> InitializeResult {
    InitializeResult {
        capabilities: ServerCapabilities {
            text_document_sync: Some(TextDocumentSyncCapability::Options(
                TextDocumentSyncOptions {
                    open_close: Some(true),
                    change: Some(TextDocumentSyncKind::FULL),
                    // The saved file is read from disk.
                    save: Some(TextDocumentSyncSaveOptions::SaveOptions(SaveOptions {
                        include_text: Some(false),
                    })),
                    ..TextDocumentSyncOptions::default()
                },
            )),
            code_lens_provider: Some(CodeLensOptions {
                resolve_provider: Some(false),
            }),
            code_action_provider: Some(CodeActionProviderCapability::Simple(true)),
            hover_provider: Some(HoverProviderCapability::Simple(true)),
            ..ServerCapabilities::default()
        },
        server_info: Some(ServerInfo {
            name: "rubycritic-lsp".to_string(),
            version: Some(rubycritic_core::VERSION.to_string()),
        }),
    }
}

fn publish_diagnostics(
    connection: &Connection,
    uri: Uri,
    diagnostics: Vec<lsp_types::Diagnostic>,
    version: Option<i32>,
) -> Result<(), BoxError> {
    let params = PublishDiagnosticsParams {
        uri,
        diagnostics,
        version,
    };
    connection
        .sender
        .send(Message::Notification(Notification::new(
            PublishDiagnostics::METHOD.to_string(),
            params,
        )))?;
    Ok(())
}

fn show_error(connection: &Connection, message: &str) -> Result<(), BoxError> {
    eprintln!("{message}");
    let params = ShowMessageParams {
        typ: MessageType::ERROR,
        message: message.to_string(),
    };
    connection
        .sender
        .send(Message::Notification(Notification::new(
            ShowMessage::METHOD.to_string(),
            params,
        )))?;
    Ok(())
}
