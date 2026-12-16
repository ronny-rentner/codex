use codex_protocol::openai_models::CatalogModel;
use codex_protocol::openai_models::ModelOrigin;
use codex_protocol::openai_models::ToolMode;

pub(super) fn unsupported_code_mode_warning(
    model_info: &CatalogModel,
    requested_mode: ToolMode,
) -> Option<String> {
    if requested_mode == ToolMode::Direct
        || matches!(model_info.tool_mode, Some(ToolMode::CodeMode | ToolMode::CodeModeOnly))
        || model_info.origin == ModelOrigin::Synthetic
    {
        return None;
    }

    let model = &model_info.slug;
    Some(format!(
        "Code Mode is enabled in configuration, but model `{model}` does not advertise Code Mode support. This may degrade model performance. Disable `features.code_mode` and `features.code_mode_only`, or select a model whose metadata enables Code Mode."
    ))
}

#[cfg(test)]
#[path = "code_mode_warning_tests.rs"]
mod tests;
