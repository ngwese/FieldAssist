// SPDX-FileCopyrightText: 2026 Greg Wuller
// SPDX-License-Identifier: MIT

//! Standalone Preferences window built on gpui Settings.

use field_ui_components::content_foreground;
use gpui_kit::component::button::Button;
use gpui_kit::component::group_box::GroupBoxVariant;
use gpui_kit::component::input::{
    InputEvent, InputState, NumberInput, NumberInputEvent, StepAction,
};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::setting::{
    SettingField, SettingGroup, SettingItem, SettingPage, Settings,
};
use gpui_kit::component::{
    ActiveTheme as _, AxisExt as _, Disableable as _, Icon, IconName, IconNamed, Sizable as _,
    Size, Theme, ThemeRegistry, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, Context, Entity, FocusHandle, Focusable, Global, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Subscription, Window, div,
};

use crate::playback::{list_output_devices, period_frame_catalog};
use crate::settings::{self, AppSettings};

const DECIMAL_STEP: f64 = 0.1;
const DECIMAL_FINE_STEP: f64 = 0.01;
const DECIMAL_PLACES: usize = 2;

struct AudioWaveformIcon;

impl IconNamed for AudioWaveformIcon {
    fn path(self) -> SharedString {
        "icons/audio-waveform.svg".into()
    }
}

/// Output-device choices for the Audio page.
///
/// Names only, and only when the Settings window is created. Rebuilding this
/// on every paint used to open each ALSA PCM.
fn output_device_options() -> Vec<(SharedString, SharedString)> {
    let mut device_options: Vec<(SharedString, SharedString)> =
        vec![("".into(), "System Default".into())];
    if let Ok(devices) = list_output_devices() {
        for info in devices {
            let name: SharedString = info.name.into();
            device_options.push((name.clone(), name));
        }
    }
    device_options
}

fn period_frame_options() -> Vec<(SharedString, SharedString)> {
    period_frame_catalog()
        .into_iter()
        .map(|frames| {
            let label: SharedString = frames.to_string().into();
            (label.clone(), label)
        })
        .collect()
}

/// Build the Settings tree bound to the global [`settings::AppSettingsStore`].
pub fn build_settings_ui(device_options: Vec<(SharedString, SharedString)>, cx: &App) -> Settings {
    let theme_options: Vec<(SharedString, SharedString)> = ThemeRegistry::global(cx)
        .sorted_themes()
        .into_iter()
        .map(|theme| {
            let name: SharedString = theme.name.clone();
            (name.clone(), name)
        })
        .collect();

    Settings::new("field-assist-settings")
        .with_size(Size::Small)
        .with_group_variant(GroupBoxVariant::Fill)
        .page(
            SettingPage::new("Application")
                .icon(IconName::Settings)
                .default_open(true)
                .description("Appearance, layout, and selection defaults")
                .group(
                    SettingGroup::new()
                        .title("Appearance")
                        .item(
                            SettingItem::new(
                                "Theme",
                                SettingField::scrollable_dropdown(
                                    theme_options,
                                    |cx| {
                                        settings::store(cx)
                                            .settings
                                            .appearance
                                            .theme_name
                                            .clone()
                                            .into()
                                    },
                                    |value, cx| {
                                        let name = value.to_string();
                                        match crate::script::theme::apply_theme_name_in_app(
                                            &name, None, cx,
                                        ) {
                                            Ok(()) => {
                                                let mode =
                                                    Theme::global(cx).mode.name().to_string();
                                                let _ = settings::update_and_save(cx, |s| {
                                                    s.appearance.theme_name = name;
                                                    s.appearance.theme_mode = mode;
                                                });
                                            }
                                            Err(err) => {
                                                eprintln!("FieldAssist: theme: {err}");
                                            }
                                        }
                                    },
                                )
                                .default_value(SharedString::from(
                                    AppSettings::default().appearance.theme_name,
                                )),
                            )
                            .description("Registered color theme"),
                        )
                        .item(
                            SettingItem::new(
                                "Mode",
                                SettingField::dropdown(
                                    vec![
                                        ("light".into(), "Light".into()),
                                        ("dark".into(), "Dark".into()),
                                    ],
                                    |cx| {
                                        settings::store(cx)
                                            .settings
                                            .appearance
                                            .theme_mode
                                            .clone()
                                            .into()
                                    },
                                    |value, cx| {
                                        let mode = value.to_string();
                                        let _ = settings::update_and_save(cx, |s| {
                                            s.appearance.theme_mode = mode.clone();
                                        });
                                        match crate::script::theme::parse_theme_mode(&mode) {
                                            Ok(parsed) => {
                                                crate::script::theme::apply_theme_mode_in_app(
                                                    parsed, None, cx,
                                                );
                                            }
                                            Err(err) => {
                                                eprintln!("FieldAssist: theme mode: {err}");
                                            }
                                        }
                                    },
                                )
                                .default_value(SharedString::from("dark")),
                            )
                            .description("Light or dark appearance"),
                        ),
                )
                .group(
                    SettingGroup::new()
                        .title("View")
                        .item(dock_switch(
                            "Explorer",
                            "Show the explorer dock by default",
                            |s| s.view.explorer,
                            |s, v| s.view.explorer = v,
                            false,
                            "view.show-explorer",
                            "view.hide-explorer",
                        ))
                        .item(dock_tab_menu(
                            "Detail",
                            "Default detail dock tab (or hide)",
                            "detail-dock-pref",
                            crate::dock_titles::DETAIL_DOCK_TAB_TITLES,
                            settings::DOCK_HIDDEN,
                            |s| s.view.detail.as_str(),
                            |s, v| s.view.detail = v.into(),
                            crate::app::apply_detail_from_settings,
                        ))
                        .item(dock_tab_menu(
                            "Script",
                            "Default script dock tab (or hide)",
                            "script-dock-pref",
                            crate::dock_titles::BOTTOM_DOCK_TAB_TITLES,
                            settings::DOCK_HIDDEN,
                            |s| s.view.script.as_str(),
                            |s, v| s.view.script = v.into(),
                            crate::app::apply_script_from_settings,
                        )),
                )
                .group(
                    SettingGroup::new()
                        .title("Selection")
                        .item(selection_switch(
                            "Zero Crossing",
                            "Snap placement to zero crossings by default",
                            |s| s.selection.zero_crossing,
                            |s, v| s.selection.zero_crossing = v,
                            true,
                        ))
                        .item(selection_switch(
                            "Snap to Marker",
                            "Snap placement to markers by default",
                            |s| s.selection.snap_to_marker,
                            |s, v| s.selection.snap_to_marker = v,
                            false,
                        ))
                        .item(selection_switch(
                            "Add at Hover",
                            "Place markers at the pointer instead of the caret",
                            |s| s.selection.add_at_hover,
                            |s, v| s.selection.add_at_hover = v,
                            true,
                        )),
                ),
        )
        .page(
            SettingPage::new("Waveform")
                .icon(Icon::new(AudioWaveformIcon))
                .default_open(true)
                .description("Playhead, representation, peak and spectrum styling")
                .group(
                    SettingGroup::new()
                        .title("General")
                        .item(
                            SettingItem::new(
                                "Follow Playhead",
                                SettingField::switch(
                                    |cx| settings::store(cx).settings.waveform.follow_playhead,
                                    |on, cx| {
                                        let _ = settings::update_and_save(cx, |s| {
                                            s.waveform.follow_playhead = on;
                                        });
                                        crate::app::apply_waveform_default_from_settings(cx);
                                    },
                                )
                                .default_value(true),
                            )
                            .description("Keep the playhead in view while playing"),
                        )
                        .item(
                            SettingItem::new(
                                "Representation",
                                SettingField::dropdown(
                                    vec![
                                        ("peaks".into(), "Peaks".into()),
                                        ("spectrum".into(), "Spectrum".into()),
                                        ("peaks_spectrum".into(), "Peaks + Spectrum".into()),
                                    ],
                                    |cx| {
                                        settings::store(cx)
                                            .settings
                                            .waveform
                                            .representation
                                            .clone()
                                            .into()
                                    },
                                    |value, cx| {
                                        let rep = value.to_string();
                                        let _ = settings::update_and_save(cx, |s| {
                                            s.waveform.set_representation_str(&rep);
                                        });
                                        crate::app::apply_waveform_default_from_settings(cx);
                                    },
                                )
                                .default_value(SharedString::from("peaks")),
                            )
                            .description("Default waveform body for new documents"),
                        ),
                )
                .group(
                    SettingGroup::new()
                        .title("Peak Styling")
                        .item(
                            SettingItem::new(
                                "Peak Rendering",
                                SettingField::dropdown(
                                    vec![
                                        ("simple".into(), "Simple".into()),
                                        ("ribbon".into(), "Ribbon".into()),
                                    ],
                                    |cx| {
                                        settings::store(cx)
                                            .settings
                                            .waveform
                                            .peak_rendering
                                            .clone()
                                            .into()
                                    },
                                    |value, cx| {
                                        let mode = value.to_string();
                                        let _ = settings::update_and_save(cx, |s| {
                                            s.waveform.set_peak_rendering_str(&mode);
                                        });
                                        crate::app::apply_waveform_default_from_settings(cx);
                                    },
                                )
                                .default_value(SharedString::from("ribbon")),
                            )
                            .description("Overview peaks: single color, or shell plus −dB ribbon"),
                        )
                        .item(waveform_decimal_field(
                            "Ribbon Shell Value",
                            "HSV value reduction for the Ribbon outer peak (0–1)",
                            "waveform-ribbon-shell",
                            0.0,
                            1.0,
                            field_ui_components::DEFAULT_RIBBON_SHELL_VALUE_REDUCE as f64,
                            |s| s.waveform.ribbon_shell_value_reduce as f64,
                            |s, v| s.waveform.set_ribbon_shell_value_reduce(v as f32),
                        ))
                        .item(waveform_decimal_field(
                            "Ribbon dB",
                            "Inner ribbon amplitude vs full peak when Ribbon (dBFS)",
                            "waveform-ribbon-db",
                            -48.0,
                            0.0,
                            field_ui_components::DEFAULT_RIBBON_DB as f64,
                            |s| s.waveform.ribbon_db as f64,
                            |s, v| s.waveform.set_ribbon_db(v as f32),
                        )),
                )
                .group(
                    SettingGroup::new().title("Spectrum Styling").item(
                        SettingItem::render(|options, window, cx| {
                            window.use_keyed_state(
                                SharedString::from(format!(
                                    "spectrum-gradient-{}-{}-{}",
                                    options.page_ix(),
                                    options.group_ix(),
                                    options.item_ix()
                                )),
                                cx,
                                |window, cx| {
                                    crate::components::spectrum_gradient_editor::SpectrumGradientEditor::new(
                                        window, cx,
                                    )
                                },
                            )
                            .clone()
                        })
                        .keywords(["spectrum", "gradient", "heatmap", "colormap"])
                        .on_reset(
                            crate::components::spectrum_gradient_editor::spectrum_gradient_is_dirty,
                            crate::components::spectrum_gradient_editor::spectrum_gradient_reset,
                        ),
                    ),
                ),
        )
        .page(
            SettingPage::new("Audio")
                .icon(IconName::HardDrive)
                .description("Playback output")
                .group(
                    SettingGroup::new()
                        .title("Device")
                        .item(
                            SettingItem::new(
                                "Output",
                                SettingField::scrollable_dropdown(
                                    device_options,
                                    |cx| {
                                        settings::store(cx)
                                            .settings
                                            .audio
                                            .output_device
                                            .clone()
                                            .unwrap_or_default()
                                            .into()
                                    },
                                    |value, cx| {
                                        let device = {
                                            let text = value.to_string();
                                            if text.is_empty() {
                                                None
                                            } else {
                                                Some(text)
                                            }
                                        };
                                        let _ = settings::update_and_save(cx, |s| {
                                            s.audio.output_device = device.clone();
                                        });
                                        crate::app::apply_audio_device_from_settings(cx);
                                    },
                                )
                                .default_value(SharedString::from("")),
                            )
                            .description("Preferred output device (substring match)"),
                        )
                        .item(
                            SettingItem::new(
                                "Buffer Size",
                                SettingField::scrollable_dropdown(
                                    period_frame_options(),
                                    |cx| {
                                        settings::store(cx)
                                            .settings
                                            .audio
                                            .buffer_size_frames
                                            .map(|frames| frames.to_string())
                                            .unwrap_or_default()
                                            .into()
                                    },
                                    |value, cx| {
                                        let frames = value.to_string().parse::<u32>().ok();
                                        let _ = settings::update_and_save(cx, |s| {
                                            s.audio.buffer_size_frames = frames;
                                        });
                                        crate::app::apply_audio_period_from_settings(cx);
                                    },
                                )
                                .on_reset(
                                    |cx| {
                                        settings::store(cx)
                                            .settings
                                            .audio
                                            .buffer_size_frames
                                            .is_some()
                                    },
                                    |_window, cx| {
                                        let _ = settings::update_and_save(cx, |s| {
                                            s.audio.buffer_size_frames = None;
                                        });
                                        crate::app::apply_audio_period_from_settings(cx);
                                    },
                                ),
                            )
                            .description(
                                "Preferred output buffer size in frames (not guaranteed)",
                            ),
                        ),
                ),
        )
        .page(
            SettingPage::new("Scripting")
                .icon(IconName::SquareTerminal)
                .description("Lua resolvers, workflows, and modules")
                .group(
                    SettingGroup::new().title("Search Path").item(
                        SettingItem::render(|options, window, cx| {
                            window
                                .use_keyed_state(
                                    SharedString::from(format!(
                                        "script-search-path-{}-{}-{}",
                                        options.page_ix(),
                                        options.group_ix(),
                                        options.item_ix()
                                    )),
                                    cx,
                                    |window, cx| {
                                        crate::components::script_search_path::ScriptSearchPathEditor::new(
                                            window, cx,
                                        )
                                    },
                                )
                                .clone()
                        })
                        .keywords(["script", "lua", "search", "path", "resolver", "workflow", "package"])
                        .on_reset(
                            crate::components::script_search_path::script_search_path_is_dirty,
                            crate::components::script_search_path::script_search_path_reset,
                        ),
                    ),
                )
                .group(
                    SettingGroup::new()
                        .title("Modules")
                        .item(scripting_policy_switch(
                            "System Package Paths",
                            "Append system-wide Lua package.path / package.cpath templates",
                            |s| s.scripting.enable_system_package_paths,
                            |s, v| s.scripting.enable_system_package_paths = v,
                            false,
                        ))
                        .item(scripting_policy_switch(
                            "Native Modules",
                            "Allow loading C modules via package.cpath / loadlib",
                            |s| s.scripting.enable_native_modules,
                            |s, v| s.scripting.enable_native_modules = v,
                            false,
                        )),
                ),
        )
        .page(
            SettingPage::new("Experimental")
                .icon(IconName::Settings)
                .description("Unstable and preview features")
                .group(
                    SettingGroup::new()
                        .title("Flags")
                        .item(flag_switch(
                            "Content Credentials",
                            "Enable Content Credentials (C2PA) tooling when available",
                            |s| s.experimental.flags.content_credentials,
                            |s, v| s.experimental.flags.content_credentials = v,
                            false,
                        ))
                        .item(flag_switch(
                            "Analysis Ops",
                            "Enable the Analyze menu and analysis commands",
                            |s| s.experimental.flags.analysis_ops,
                            |s, v| s.experimental.flags.analysis_ops = v,
                            false,
                        )),
                ),
        )
}

fn flag_switch(
    title: &'static str,
    description: &'static str,
    get: fn(&AppSettings) -> bool,
    set: fn(&mut AppSettings, bool),
    default: bool,
) -> SettingItem {
    SettingItem::new(
        title,
        SettingField::switch(
            move |cx| get(&settings::store(cx).settings),
            move |on, cx| {
                let _ = settings::update_and_save(cx, |s| set(s, on));
                crate::app::apply_experimental_from_settings(cx);
            },
        )
        .default_value(default),
    )
    .description(description)
}

fn scripting_policy_switch(
    title: &'static str,
    description: &'static str,
    get: fn(&AppSettings) -> bool,
    set: fn(&mut AppSettings, bool),
    default: bool,
) -> SettingItem {
    SettingItem::new(
        title,
        SettingField::switch(
            move |cx| get(&settings::store(cx).settings),
            move |on, cx| {
                let _ = settings::update_and_save(cx, |s| set(s, on));
                crate::app::apply_scripting_policy_from_settings(cx);
            },
        )
        .default_value(default),
    )
    .description(description)
}

fn dock_switch(
    title: &'static str,
    description: &'static str,
    get: fn(&AppSettings) -> bool,
    set: fn(&mut AppSettings, bool),
    default: bool,
    show_cmd: &'static str,
    hide_cmd: &'static str,
) -> SettingItem {
    SettingItem::new(
        title,
        SettingField::switch(
            move |cx| get(&settings::store(cx).settings),
            move |on, cx| {
                let _ = settings::update_and_save(cx, |s| set(s, on));
                let cmd = if on { show_cmd } else { hide_cmd };
                let _ = crate::commands::dispatch(cmd, cx);
            },
        )
        .default_value(default),
    )
    .description(description)
}

fn dock_pref_label(value: &str) -> SharedString {
    if value == settings::DOCK_HIDDEN {
        "Hidden".into()
    } else {
        value.to_string().into()
    }
}

fn dock_tab_menu(
    title: &'static str,
    description: &'static str,
    button_id: &'static str,
    tabs: &'static [&'static str],
    default: &'static str,
    get: fn(&AppSettings) -> &str,
    set: fn(&mut AppSettings, &str),
    apply: fn(&mut App),
) -> SettingItem {
    SettingItem::new(
        title,
        SettingField::render(move |options, _, cx| {
            let current = get(&settings::store(cx).settings).to_string();
            let label = dock_pref_label(&current);
            Button::new(button_id)
                .label(label)
                .dropdown_caret(true)
                .outline()
                .disabled(options.is_disabled())
                .with_size(options.size())
                .dropdown_menu(move |mut menu, _, _| {
                    let checked = current == settings::DOCK_HIDDEN;
                    menu = menu.item(PopupMenuItem::new("Hidden").checked(checked).on_click(
                        move |_, _, cx| {
                            let _ = settings::update_and_save(cx, |s| {
                                set(s, settings::DOCK_HIDDEN);
                            });
                            apply(cx);
                        },
                    ));
                    menu = menu.separator();
                    for tab in tabs {
                        let value = (*tab).to_string();
                        let checked = current == *tab;
                        menu = menu.item(PopupMenuItem::new(*tab).checked(checked).on_click(
                            move |_, _, cx| {
                                let value = value.clone();
                                let _ = settings::update_and_save(cx, |s| set(s, &value));
                                apply(cx);
                            },
                        ));
                    }
                    menu
                })
        })
        .on_reset(
            move |cx| get(&settings::store(cx).settings) != default,
            move |_, cx| {
                let _ = settings::update_and_save(cx, |s| set(s, default));
                apply(cx);
            },
        ),
    )
    .description(description)
}

fn selection_switch(
    title: &'static str,
    description: &'static str,
    get: fn(&AppSettings) -> bool,
    set: fn(&mut AppSettings, bool),
    default: bool,
) -> SettingItem {
    SettingItem::new(
        title,
        SettingField::switch(
            move |cx| get(&settings::store(cx).settings),
            move |on, cx| {
                let _ = settings::update_and_save(cx, |s| set(s, on));
                crate::app::apply_selection_defaults_from_settings(cx);
            },
        )
        .default_value(default),
    )
    .description(description)
}

fn format_decimal(value: f64) -> SharedString {
    SharedString::from(format!("{value:.DECIMAL_PLACES$}"))
}

fn quantize_decimal(value: f64, min: f64, max: f64) -> f64 {
    let scale = 10f64.powi(DECIMAL_PLACES as i32);
    ((value.clamp(min, max) * scale).round() / scale).clamp(min, max)
}

fn persist_decimal(set: fn(&mut AppSettings, f64), value: f64, cx: &mut App) {
    let _ = settings::update_and_save(cx, |s| set(s, value));
    crate::app::apply_waveform_default_from_settings(cx);
}

/// Number stepper showing two decimals; ±0.1, or ±0.01 while Shift is held.
fn waveform_decimal_field(
    title: &'static str,
    description: &'static str,
    field_id: &'static str,
    min: f64,
    max: f64,
    default: f64,
    get: fn(&AppSettings) -> f64,
    set: fn(&mut AppSettings, f64),
) -> SettingItem {
    SettingItem::new(
        title,
        SettingField::render(move |options, window, cx| {
            let value = quantize_decimal(get(&settings::store(cx).settings), min, max);
            let state_entity = window.use_keyed_state(
                SharedString::from(format!(
                    "decimal-{}-{}-{}-{}",
                    field_id,
                    options.page_ix(),
                    options.group_ix(),
                    options.item_ix()
                )),
                cx,
                |window, cx| {
                    let input = cx.new(|cx| {
                        // Default InputState uses Fixed(1.) steps and never emits
                        // NumberInputEvent::Step. Clear that so we own stepping.
                        let mut state =
                            InputState::new(window, cx).default_value(format_decimal(value));
                        state.set_step(None, window, cx);
                        state
                    });
                    let _subscriptions = vec![
                        cx.subscribe_in(&input, window, {
                            move |state: &mut DecimalFieldState,
                                  input,
                                  event: &NumberInputEvent,
                                  window,
                                  cx| {
                                let NumberInputEvent::Step(action) = event;
                                let Ok(current) = input.read(cx).value().parse::<f64>() else {
                                    return;
                                };
                                let step = if window.modifiers().shift {
                                    DECIMAL_FINE_STEP
                                } else {
                                    DECIMAL_STEP
                                };
                                let next = match *action {
                                    StepAction::Increment => current + step,
                                    StepAction::Decrement => current - step,
                                };
                                let clamped = quantize_decimal(next, min, max);
                                if (clamped - current).abs() < 1e-12 {
                                    return;
                                }
                                let text = format_decimal(clamped);
                                input.update(cx, |input, cx| {
                                    input.set_value(text, window, cx);
                                });
                                persist_decimal(set, clamped, cx);
                                state.initial_value = clamped;
                            }
                        }),
                        cx.subscribe_in(&input, window, {
                            move |state: &mut DecimalFieldState,
                                  input,
                                  event: &InputEvent,
                                  window,
                                  cx| {
                                match event {
                                    InputEvent::Change => {
                                        // Persist when the text parses, but do not
                                        // rewrite mid-keystroke (that blocks decimals).
                                        let raw = input.read(cx).value();
                                        let Ok(parsed) = raw.parse::<f64>() else {
                                            return;
                                        };
                                        let clamped = quantize_decimal(parsed, min, max);
                                        if (clamped - state.initial_value).abs() < 1e-9 {
                                            return;
                                        }
                                        persist_decimal(set, clamped, cx);
                                        state.initial_value = clamped;
                                    }
                                    InputEvent::Blur => {
                                        let raw = input.read(cx).value();
                                        let parsed =
                                            raw.parse::<f64>().unwrap_or(state.initial_value);
                                        let clamped = quantize_decimal(parsed, min, max);
                                        let text = format_decimal(clamped);
                                        if raw != text.as_ref() {
                                            input.update(cx, |input, cx| {
                                                input.set_value(text, window, cx);
                                            });
                                        }
                                        if (clamped - state.initial_value).abs() >= 1e-9 {
                                            persist_decimal(set, clamped, cx);
                                            state.initial_value = clamped;
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }),
                    ];
                    DecimalFieldState {
                        input,
                        initial_value: value,
                        _subscriptions,
                    }
                },
            );

            state_entity.update(cx, |state, cx| {
                // Keep caller-owned stepping even if a prior keyed state still
                // has InputState's default Fixed(1.) step.
                state.input.update(cx, |input, cx| {
                    input.set_step(None, window, cx);
                });
                if (state.initial_value - value).abs() >= 1e-9 {
                    state.initial_value = value;
                    state.input.update(cx, |input, cx| {
                        input.set_value(format_decimal(value), window, cx);
                    });
                }
            });

            let state = state_entity.read(cx);
            NumberInput::new(&state.input)
                .disabled(options.is_disabled())
                .with_size(options.size())
                .map(|this| {
                    if options.layout().is_horizontal() {
                        this.w_32()
                    } else {
                        this.w_full()
                    }
                })
        })
        .on_reset(
            move |cx| {
                let current = quantize_decimal(get(&settings::store(cx).settings), min, max);
                (current - quantize_decimal(default, min, max)).abs() >= 1e-9
            },
            move |_, cx| {
                let value = quantize_decimal(default, min, max);
                persist_decimal(set, value, cx);
            },
        ),
    )
    .description(description)
}

struct DecimalFieldState {
    input: Entity<InputState>,
    initial_value: f64,
    _subscriptions: Vec<Subscription>,
}

/// Root view for the Preferences window.
pub struct SettingsView {
    focus_handle: FocusHandle,
    device_options: Vec<(SharedString, SharedString)>,
}

impl SettingsView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        settings::ensure_store(cx);
        // Refresh from disk so the dialog matches settings.json even when no
        // editor init has run yet (e.g. Settings opened with no main window).
        settings::reload_from_disk(cx);
        Self {
            focus_handle: cx.focus_handle(),
            device_options: output_device_options(),
        }
    }
}

impl Focusable for SettingsView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // SettingItem titles use Label, which paints `theme.foreground`. FieldAssist
        // mutes chrome foreground; use content ink so names stay bright and only
        // descriptions (explicit muted_foreground) read secondary.
        let content = content_foreground(cx);
        Theme::global_mut(cx).foreground = content;

        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(content)
            .text_sm()
            .child(crate::components::window_chrome::window_title_bar(
                "Settings",
            ))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(build_settings_ui(self.device_options.clone(), cx)),
            )
    }
}

#[derive(Clone, Copy)]
struct SettingsWindow(gpui_kit::AnyWindowHandle);

impl Global for SettingsWindow {}

struct SettingsWindowOpening;

impl Global for SettingsWindowOpening {}

fn window_is_open(cx: &App, handle: gpui_kit::AnyWindowHandle) -> bool {
    cx.windows().iter().any(|window| *window == handle)
}

/// Open or focus the singleton Settings window.
pub fn open_settings_window(cx: &mut App) {
    settings::ensure_store(cx);

    if let Some(SettingsWindow(handle)) = cx.try_global::<SettingsWindow>().copied() {
        if window_is_open(cx, handle) {
            let _ = handle.update(cx, |_, window, _| {
                window.activate_window();
            });
            return;
        }
        let _ = cx.remove_global::<SettingsWindow>();
    }

    if cx.has_global::<SettingsWindowOpening>() {
        return;
    }

    use gpui_kit::{point, px};

    let (origin, size) = (
        point(px(160.), px(120.)),
        crate::components::window_chrome::window_size(880., 640.),
    );
    let options = crate::components::window_chrome::themed_window_options("Settings", origin, size);

    cx.set_global(SettingsWindowOpening);
    let opening = gpui_kit::open_window(options, cx, |window, cx| {
        let view = cx.new(SettingsView::new);
        window.focus(&view.focus_handle(cx), cx);
        view
    });
    cx.spawn(async move |cx| {
        let result = opening.await;
        cx.update(|cx| {
            let _ = cx.remove_global::<SettingsWindowOpening>();
            match result {
                Ok((handle, _)) => {
                    cx.set_global(SettingsWindow(handle));
                }
                Err(err) => {
                    eprintln!("failed to open Settings window: {err}");
                }
            }
        });
    })
    .detach();
}

/// Clear the Settings singleton when that window closes.
pub fn on_settings_window_closed(cx: &mut App, id: gpui_kit::WindowId) {
    if let Some(SettingsWindow(handle)) = cx.try_global::<SettingsWindow>().copied() {
        if handle.window_id() == id {
            let _ = cx.remove_global::<SettingsWindow>();
            crate::app::apply_muted_chrome(cx);
        }
    }
}
