//! Small programs of the owner that run inside WavePost.

use schemars::JsonSchema;
use serde::Deserialize;

use super::Scope::{Admin, Read};
use super::Verb::{Delete, Get, Patch, Post};
use super::{DONE, Nothing, Op, op};
use crate::plugins::{Change, Install};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "OnePlugin")]
struct One {
    id: String,
}

pub fn ops() -> Vec<Op> {
    vec![
        op(
            "plugins.list",
            Get,
            "/plugins",
            Read,
            "List the plugins, and how each one does.",
            |cx, _: Nothing| async move { cx.core.plugins(&cx.caller) },
        ),
        op(
            "plugins.catalog",
            Get,
            "/plugins/catalog",
            Read,
            "List the plugins that come with WavePost, with the settings each one has.",
            |cx, _: Nothing| async move { cx.core.plugin_catalog().await },
        ),
        op("plugins.get", Get, "/plugins/{id}", Read, "Read one plugin with its source.", |cx, i: One| async move {
            cx.core.plugin(&cx.caller, &i.id)
        }),
        op(
            "plugins.install",
            Post,
            "/plugins",
            Admin,
            "Install a plugin from the catalog or from its source. An id that is there already gets the new source and \
             keeps its settings.",
            |cx, i: Install| async move { cx.core.install_plugin(&cx.caller, i).await },
        )
        .status(201),
        op(
            "plugins.update",
            Patch,
            "/plugins/{id}",
            Admin,
            "Change the settings, the permissions or the device of a plugin, pause it, or let it go on.",
            |cx, i: Change| async move { cx.core.change_plugin(&cx.caller, i).await },
        ),
        op(
            "plugins.log",
            Get,
            "/plugins/{id}/log",
            Read,
            "Read the last lines a plugin wrote, and how many events it missed.",
            |cx, i: One| async move { cx.core.plugin_log(&cx.caller, &i.id) },
        ),
        op(
            "plugins.delete",
            Delete,
            "/plugins/{id}",
            Admin,
            "Remove a plugin with everything it kept.",
            |cx, i: One| async move {
                cx.core.remove_plugin(&cx.caller, &i.id).await?;
                Ok(DONE)
            },
        ),
    ]
}
