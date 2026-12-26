#![deny(unsafe_code)]

use runecall_plugin_sdk::builders::*;
use runecall_plugin_sdk::proto::PROTOCOL_VERSION;
use runecall_plugin_sdk::proto::rpc::{
    ActionInvokedParams, CommandOpenParams, InitializeParams, InitializeResult,
};
use runecall_plugin_sdk::{HostClient, Plugin, SdkError, run_stdio};
use serde_json::json;

const VIEW_BROWSE: &str = "browse";
const DEFAULT_GREETING: &str = "Hello";

struct SampleItem {
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    url: &'static str,
    details: &'static str,
}

const SAMPLE_ITEMS: &[SampleItem] = &[
    SampleItem {
        id: "template-guide",
        title: "Plugin Developer Guide",
        subtitle: "Manifest schema, views, icons, and permissions",
        url: "https://github.com/nerhZ/Runecall-Plugins/blob/main/BUILDING_PLUGINS.md",
        details: "Read `BUILDING_PLUGINS.md` in `Runecall-Plugins` for the full reference on views, host services, OAuth, and Marketplace submissions.",
    },
    SampleItem {
        id: "marketplace",
        title: "Runecall Plugins Registry",
        subtitle: "Browse published plugins and submit PRs",
        url: "https://github.com/nerhZ/Runecall-Plugins",
        details: "When your plugin is ready, push a `v0.1.0` tag to build all 4 platforms in GitHub Actions and open a PR adding your entry to `index.json`.",
    },
    SampleItem {
        id: "runecall",
        title: "Runecall",
        subtitle: "Keyboard-first command overlay built with Rune",
        url: "https://github.com/nerhZ/Runecall",
        details: "Runecall renders your plugin's declarative UI natively using the user's active theme, animations, and keyboard shortcuts.",
    },
];

struct MyPlugin {
    greeting: String,
}

impl Default for MyPlugin {
    fn default() -> Self {
        Self {
            greeting: DEFAULT_GREETING.to_owned(),
        }
    }
}

fn named_icon(name: &str) -> IconRef {
    IconRef {
        source: IconSource::Named(name.to_owned()),
        tint: None,
        rounded: false,
    }
}

impl MyPlugin {
    fn build_browse_view(&self) -> ListView {
        let items: Vec<ListItem> = SAMPLE_ITEMS
            .iter()
            .map(|item| {
                let actions = ActionPanel::new().section(ActionSection {
                    title: None,
                    actions: vec![
                        Action::callback("ping", "Send Ping", json!({ "title": item.title }))
                            .icon(named_icon("star"))
                            .tone(Tone::Accent),
                        Action::open_uri("open-url", "Open in Browser", item.url)
                            .icon(named_icon("external-link")),
                        Action::copy_text("copy-url", "Copy URL", item.url, false)
                            .shortcut("Ctrl+C")
                            .icon(named_icon("copy")),
                    ],
                });

                ListItem::new(item.id, item.title)
                    .subtitle(item.subtitle)
                    .icon(named_icon("plug"))
                    .detail(DetailContent {
                        markdown: Some(format!("### {}\n\n{}", item.title, item.details)),
                        metadata: vec![
                            MetadataItem::Label {
                                title: "Item ID".to_owned(),
                                value: item.id.to_owned(),
                                tone: Tone::Neutral,
                            },
                            MetadataItem::Label {
                                title: "URL".to_owned(),
                                value: item.url.to_owned(),
                                tone: Tone::Accent,
                            },
                        ],
                        ..DetailContent::default()
                    })
                    .actions(actions)
            })
            .collect();

        ListView::new(VIEW_BROWSE, "My Plugin")
            .placeholder("Filter sample items...")
            .client_filtering(true)
            .showing_detail(true)
            .section(ListSection {
                title: Some("Getting Started".to_owned()),
                subtitle: None,
                items,
            })
    }

    fn apply_preferences(
        &mut self,
        preferences: &std::collections::BTreeMap<String, serde_json::Value>,
    ) {
        let custom = preferences
            .get("greeting")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty());
        self.greeting = custom.unwrap_or(DEFAULT_GREETING).to_owned();
    }

    fn handle_ping(&self, payload: &serde_json::Value) -> RenderFrame {
        let title = payload
            .get("title")
            .and_then(|value| value.as_str())
            .unwrap_or("My Plugin");
        RenderFrame::noop().with_toast(Toast {
            title: format!("{} from My Plugin", self.greeting),
            message: Some(format!("Pinged {title}")),
            style: ToastStyle::Success,
        })
    }
}

impl Plugin for MyPlugin {
    fn initialize(
        &mut self,
        params: InitializeParams,
        _host: &mut HostClient<'_>,
    ) -> Result<InitializeResult, SdkError> {
        if params.protocol_version != PROTOCOL_VERSION {
            return Err(SdkError::ProtocolMismatch {
                expected: PROTOCOL_VERSION,
                got: params.protocol_version,
            });
        }
        self.apply_preferences(&params.preferences);
        Ok(InitializeResult {
            protocol_version: PROTOCOL_VERSION,
            capabilities: Vec::new(),
        })
    }

    fn open_command(
        &mut self,
        _params: CommandOpenParams,
        _host: &mut HostClient<'_>,
    ) -> Result<RenderFrame, SdkError> {
        Ok(RenderFrame::replace(self.build_browse_view()))
    }

    fn action_invoked(
        &mut self,
        params: ActionInvokedParams,
        _host: &mut HostClient<'_>,
    ) -> Result<RenderFrame, SdkError> {
        if params.action_id == "ping" {
            return Ok(self.handle_ping(&params.payload));
        }
        Ok(RenderFrame::noop())
    }
}

fn main() {
    let mut plugin = MyPlugin::default();
    if let Err(err) = run_stdio(&mut plugin) {
        eprintln!("runecall-my-plugin: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browse_view_contains_sample_items() {
        let plugin = MyPlugin::default();
        let view = plugin.build_browse_view();
        assert_eq!(view.id, VIEW_BROWSE);
        assert!(view.client_filtering);
        assert!(view.showing_detail);
        assert_eq!(view.sections.len(), 1);
        assert_eq!(view.sections[0].items.len(), SAMPLE_ITEMS.len());
    }

    #[test]
    fn ping_action_uses_greeting_preference() {
        let mut plugin = MyPlugin::default();
        let default_frame = plugin.handle_ping(&json!({ "title": "Plugin Developer Guide" }));
        assert_eq!(default_frame.nav, NavDirective::Noop);
        let default_toast = default_frame.toast.expect("ping should return a toast");
        assert_eq!(default_toast.title, "Hello from My Plugin");
        assert_eq!(
            default_toast.message.as_deref(),
            Some("Pinged Plugin Developer Guide")
        );
        assert_eq!(default_toast.style, ToastStyle::Success);

        let mut prefs = std::collections::BTreeMap::new();
        prefs.insert("greeting".to_owned(), json!("Howdy"));
        plugin.apply_preferences(&prefs);
        let custom_frame = plugin.handle_ping(&json!({ "title": "Runecall" }));
        assert_eq!(custom_frame.toast.unwrap().title, "Howdy from My Plugin");
    }
}
