//! The app's side of the web interface: what each pane shows, the menus,
//! and what the user's clicks there do. Menus are built as data here, so
//! the classic egui menu bar draws the same items.

use super::*;
use crate::theme::Theme;
use crate::ui_model::{self, Item};
use crate::webui::{Msg, Pane, PaneState, WebUi};
use serde_json::{json, Value};
use std::sync::Arc;

/// Height of the top bar (menus, tools and the tool options strip) and the
/// status bar, in points.
pub(super) const TOP_H: f32 = 105.0;
/// The top bands without the tool options strip (Select, with nothing to set).
pub(super) const TOP_H_SHORT: f32 = 75.0;
pub(super) const STATUS_H: f32 = 26.0;
/// Size of the 3D view's navigation buttons.
const NAV_W: f32 = 420.0;
const NAV_H: f32 = 34.0;

thread_local! {
    static LEFT_CACHE: std::cell::RefCell<Option<LeftCache>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
thread_local! {
    /// How many times the left column's tree was built (tests).
    static LEFT_BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What the left column's tree was built for, besides the model's
/// revision and marks: the project, how its elements were listed, and the
/// app's own part. Compared field by field (W-3: the selection was
/// written out as text every frame to make the key, 0.5 ms with 10,000
/// selected).
struct LeftKey {
    doc: creabim_core::document::DocId,
    listed: u64,
    selection: crate::selection::Selection,
    active_view: Option<ElementId>,
    folded: bool,
    theme: &'static str,
    profile: Option<String>,
}

/// The left column's tree as last built, and what it was built from.
struct LeftCache {
    key: LeftKey,
    /// The model's revision it was last checked at.
    revision: u64,
    /// The marks it shows: numbered by place, a move can change them
    /// while the listing stays.
    marks: Marks,
    value: Value,
    /// `value` written out, for its pane.
    text: Arc<str>,
    /// New whenever `value` is made again.
    version: u64,
}

impl LeftCache {
    /// `value` made again: written out once, under a new version.
    fn made(&mut self, value: Value) {
        static VERSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        #[cfg(test)]
        LEFT_BUILT.with(|b| b.set(b.get() + 1));
        self.text = Arc::from(value.to_string());
        self.value = value;
        self.version = VERSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The marks the tree shows: the numbered ones, and the objects' types'.
#[derive(PartialEq)]
struct Marks {
    numbered: std::collections::HashMap<ElementId, String>,
    types: std::collections::HashMap<ElementId, String>,
}

impl Marks {
    fn of(model: &creabim_core::Model) -> Self {
        Marks {
            numbered: creabim_core::marks::marks(model),
            types: creabim_core::marks::object_marks(model),
        }
    }
}

pub(super) struct Shell {
    pub web: Option<WebUi>,
    /// Why the web interface couldn't start, when it couldn't.
    pub failed: Option<String>,
    /// The classic egui panels, by choice.
    pub classic: bool,
    pub theme: Theme,
    /// The theme and panel widths, kept between sessions.
    pub settings: crate::files::Settings,
    popup: Option<Popup>,
    /// A web row's hint to show as the app's own themed tooltip (MU26):
    /// its text and the control it is for, in window points.
    web_tip: Option<(String, egui::Rect)>,
    /// Keys pressed while a page had the keyboard, for the views.
    pub keys: Vec<egui::Event>,
    /// Ctrl, Shift or Alt came with the keys fed last frame, and are to
    /// be let go of now.
    keys_held: bool,
    /// A right-click menu was asked for from the 3D view this frame.
    pub menu_3d: bool,
    /// The open right-click menu came from the 3D view (else a 2D pane).
    pub(super) context_3d: bool,
    /// Give the popup the keyboard once it is shown (the palette).
    focus_popup: bool,
    /// The ground grid spacing being typed, while its window is open.
    pub ground_custom: Option<String>,
    /// The Help panel: open or not, and its page.
    pub help: super::helpui::HelpState,
    /// The tool options strip as its page last measured it, for what goes
    /// in its More menu.
    pub bar: Option<crate::optionbar::Measure>,
    /// The tool the tools row last showed its tab for: a tool picked by
    /// its key, off the tab shown, brings its own tab.
    tab_tool: Option<Tool>,
    /// AutoCAD's Drafting Settings window is open.
    pub drafting_settings: bool,
    /// The drafting layers' manager is open.
    pub layer_manager: bool,
    /// The UCS manager (UCSMAN) is open.
    pub ucs_manager: bool,
}

impl Default for Shell {
    fn default() -> Self {
        Self {
            web: None,
            failed: None,
            classic: std::env::var_os("CREABIM_CLASSIC_UI").is_some(),
            theme: Theme::default(),
            settings: Default::default(),
            popup: None,
            web_tip: None,
            keys: vec![],
            keys_held: false,
            menu_3d: false,
            context_3d: false,
            focus_popup: false,
            ground_custom: None,
            help: Default::default(),
            bar: None,
            tab_tool: None,
            drafting_settings: false,
            layer_manager: false,
            ucs_manager: false,
        }
    }
}

impl Shell {
    /// Take a bar's tooltip away (MU26).
    pub fn drop_web_tip(&mut self) {
        self.web_tip = None;
    }

    /// Feed the keys pressed while a page had the keyboard to the views.
    /// egui keeps Ctrl, Shift and Alt from `ModifiersChanged` events, not
    /// from each key, and the window saw none of them go down while the
    /// page had the keyboard. So the keys' own modifiers are set for the
    /// frame they arrive in and let go of in the next: otherwise Ctrl+S
    /// over a view reads as S, which scales. True when a next frame is
    /// needed to let go of them.
    pub fn feed_keys(&mut self, raw: &mut egui::RawInput) -> bool {
        if std::mem::take(&mut self.keys_held) {
            // first, so a real change this frame still wins
            raw.events
                .insert(0, egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        }
        let held = self.keys.iter().find_map(|e| match e {
            egui::Event::Key { modifiers, .. } if !modifiers.is_none() => Some(*modifiers),
            _ => None,
        });
        if let Some(m) = held {
            raw.events.push(egui::Event::ModifiersChanged(m));
            self.keys_held = true;
        }
        raw.events.append(&mut self.keys);
        self.keys_held
    }
}

#[derive(Clone)]
struct Popup {
    key: String,
    /// Top-left corner, in points.
    at: egui::Pos2,
    /// When the popup opens upwards, where its bottom goes.
    up: Option<f32>,
    /// The top of the button it opened from: a menu with no room below it
    /// opens upwards from there instead.
    above: Option<f32>,
    size: egui::Vec2,
    /// How far right of the page's left edge the menu itself starts: its
    /// open submenus can sit to its left, and the menu stays where it opened.
    lead: f32,
}

pub(super) fn view_style_icon(s: ViewStyle) -> &'static str {
    match s {
        ViewStyle::HiddenLine => "render-hidden-line",
        ViewStyle::Shaded => "render-edges",
        ViewStyle::Wireframe => "render-wireframe",
        ViewStyle::White => "render-hidden-line",
        ViewStyle::Maquette => "render-hidden-line",
    }
}

pub(crate) fn tool_icon(t: Tool) -> &'static str {
    match t {
        Tool::Select => "mouse-pointer-2",
        Tool::Wall => "wall",
        Tool::Door => "door",
        Tool::Window => "window",
        Tool::Opening => "opening",
        Tool::Slab => "slab",
        Tool::Shaft => "shaft",
        Tool::Mass => "box",
        Tool::Section => "scissors-line-dashed",
        Tool::Elevation => "elevation",
        Tool::Dimension => "dimension",
        Tool::Tag => "tag",
        Tool::Angle => "angle",
        Tool::Radius => "radius",
        Tool::Diameter => "diameter",
        Tool::ArcLength => "arc-length",
        Tool::Note => "message-square-text",
        Tool::SpotLevel => "spot-level",
        Tool::Sketch => "pen-tool",
        Tool::Guide => "guide",
        Tool::Grid => "grid-lines",
        Tool::Column => "column",
        Tool::Beam => "beam",
        Tool::Roof => "roof",
        Tool::Stair => "stair",
        Tool::Railing => "railing",
        Tool::Footing => "footing",
        Tool::Level => "level",
        Tool::Align => "align-start-vertical",
        Tool::Object => "object",
        Tool::Extrusion => "extrusion",
        Tool::Sweep => "sweep",
        Tool::Void => "void",
        Tool::Terrain => "terrain",
        Tool::Paving => "paving",
        Tool::Planting => "planting",
        Tool::Room => "room",
        Tool::RoomSeparator => "room-separator",
        Tool::Ceiling => "ceiling",
        Tool::Callout => "callout",
        Tool::Camera => "camera",
        Tool::Detail => "detail-component",
    }
}

fn tool_group(t: Tool) -> u8 {
    match t {
        Tool::Select | Tool::Align => 0,
        Tool::Wall
        | Tool::Door
        | Tool::Window
        | Tool::Opening
        | Tool::Slab
        | Tool::Shaft
        | Tool::Mass
        | Tool::Column
        | Tool::Beam
        | Tool::Roof
        | Tool::Stair
        | Tool::Railing
        | Tool::Footing
        | Tool::Object
        | Tool::Extrusion
        | Tool::Sweep
        | Tool::Void
        | Tool::Room
        | Tool::RoomSeparator
        | Tool::Ceiling => 1,
        Tool::Terrain | Tool::Paving | Tool::Planting => 5,
        Tool::Section | Tool::Elevation | Tool::Callout | Tool::Camera => 2,
        Tool::Dimension
        | Tool::Tag
        | Tool::Angle
        | Tool::Radius
        | Tool::Diameter
        | Tool::ArcLength
        | Tool::Note
        | Tool::Detail
        | Tool::SpotLevel => 3,
        Tool::Sketch | Tool::Guide | Tool::Grid | Tool::Level => 4,
    }
}

pub(super) fn icon_name(i: Icon) -> &'static str {
    match i {
        Icon::Storey => "layers-3",
        Icon::Grid => "grid-lines",
        Icon::Wall => "wall",
        Icon::Slab => "slab",
        Icon::Door => "door",
        Icon::Window => "window",
        Icon::Roof => "roof",
        Icon::Column => "column",
        Icon::Beam => "beam",
        Icon::Mass => "box",
        Icon::Material => "palette",
        Icon::Plan => "map",
        Icon::Section => "scissors-line-dashed",
        Icon::Elevation => "elevation",
        Icon::View3d => "view-3d",
        Icon::Schedule => "table-2",
        Icon::Sheet => "file-text",
        Icon::Viewport => "frame",
        Icon::Dimension => "dimension",
        Icon::Tag => "tag",
        Icon::Sketch => "pen-tool",
        Icon::Guide => "guide",
        Icon::CropBox => "crop-box",
    }
}

/// A plain name for a group of the project browser.
/// The project browser's group an element is listed in: every kind of
/// type in one, the rest by IFC class.
fn class_of(e: &Element) -> String {
    match e.kind {
        ElementKind::ElementType(_) => "ElementType".to_string(),
        _ => e.ifc_class().to_string(),
    }
}

fn group_title(class: &str) -> String {
    match class {
        "View" => "Views".into(),
        "Sheet" => "Sheets".into(),
        "Viewport" => "Viewports".into(),
        "IfcBuildingStorey" => "Levels".into(),
        "IfcBuildingElementProxy" => "Masses".into(),
        "Sketch" => "Sketches".into(),
        "IfcMaterial" => "Materials".into(),
        "IfcMaterialLayerSet" => "Assemblies".into(),
        "ElementType" => "Types".into(),
        "IfcOpeningElement" => "Openings and shafts".into(),
        "TextStyle" => "Text styles".into(),
        "CropBox" => "Crop boxes".into(),
        "IfcFurniture" => "Furniture and fixtures".into(),
        "IfcSpace" => "Rooms".into(),
        "IfcVirtualElement" => "Room separators".into(),
        "IfcCovering" => "Ceilings".into(),
        c => {
            let c = c.strip_prefix("Ifc").unwrap_or(c);
            if c.ends_with('s') {
                c.to_string()
            } else {
                format!("{c}s")
            }
        }
    }
}

/// The icon of a schedule of `c`.
fn schedule_icon(c: ScheduleCategory) -> &'static str {
    match c {
        ScheduleCategory::Doors => "door-open",
        ScheduleCategory::Windows => "app-window",
        ScheduleCategory::Walls => "brick-wall",
        ScheduleCategory::Slabs => "layers-2",
        ScheduleCategory::Structure => "rectangle-vertical",
        ScheduleCategory::Furniture => "sofa",
        ScheduleCategory::Fixtures => "fixtures",
        ScheduleCategory::Rooms => "room",
        ScheduleCategory::Materials => "table-2",
    }
}

/// The New schedule submenu, one entry a category.
fn schedule_items() -> Vec<Item> {
    ScheduleCategory::ALL
        .iter()
        .enumerate()
        .map(|(i, c)| Item::new(format!("new.schedule:{i}"), c.label()).icon(schedule_icon(*c)))
        .collect()
}

fn command_icon(c: Command) -> &'static str {
    match c {
        Command::Undo => "undo-2",
        Command::Redo => "redo-2",
        Command::Move => "move",
        Command::Rotate => "rotate-cw",
        Command::Scale => "scaling",
        Command::Mirror => "flip-horizontal-2",
        Command::Offset => "offset",
        Command::Duplicate => "duplicate",
        Command::Copy => "copy",
        Command::Cut => "scissors",
        Command::Paste => "clipboard-paste",
        Command::Delete => "trash-2",
        Command::Hide => "eye-off",
        Command::Isolate => "circle-dot-dashed",
        Command::ShowAll => "eye",
        Command::SelectAll => "square-dashed-mouse-pointer",
        Command::SelectNone => "square-dashed",
        Command::CursorHere => "crosshair",
        Command::WorkplaneHere => "square-dashed",
    }
}

/// The modifier keys held this frame (1 Shift, 2 Ctrl, 4 Alt), for the
/// status bar's mouse hints.
pub(super) static MODS: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

impl CreaBimApp {
    /// Make a symbol of the plain linework selected, and select the one
    /// placed where it was.
    pub(super) fn make_symbol(&mut self) {
        let model = self.doc.model();
        let name = (1..)
            .map(|n| format!("Symbol {n}"))
            .find(|n| !model.iter().any(|e| &e.name == n))
            .expect("unbounded");
        let Some((tx, placed)) =
            creabim_core::detail::make_symbol(model, &self.selection.all(), &name)
        else {
            self.plan.status = Some(
                "Make symbol: select the linework to make it of first (lines, circles, arcs... in one view)."
                    .into(),
            );
            return;
        };
        match self.doc.commit(tx) {
            Ok(()) => {
                self.selection.only(placed);
                self.plan.status = Some(format!(
                    "{name} made. Rename it in Properties; place it again with the Detail tool."
                ));
            }
            Err(e) => self.plan.status = Some(e.to_string()),
        }
    }

    fn cmd_item(&self, c: Command) -> Item {
        let enabled = match c {
            Command::Undo => self.doc.can_undo(),
            Command::Redo => self.doc.can_redo(),
            Command::Paste => !self.clipboard.is_empty(),
            Command::ShowAll => !self.hidden.is_empty(),
            c => self.selection.is_some() || !c.needs_selection(),
        };
        let label = match c {
            Command::Undo => self
                .doc
                .undo_label()
                .map_or("Undo".into(), |l| format!("Undo {l}")),
            Command::Redo => self
                .doc
                .redo_label()
                .map_or("Redo".into(), |l| format!("Redo {l}")),
            Command::Delete if self.selection.len() > 1 => {
                format!("Delete {} selected", self.selection.len())
            }
            c => c.label().into(),
        };
        let running = self
            .plan
            .modal
            .as_ref()
            .map(|m| m.mode)
            .or(self.plan.armed.map(|a| a.0))
            .is_some_and(|m| {
                matches!(
                    (m, c),
                    (crate::modal::Mode::Move, Command::Move)
                        | (crate::modal::Mode::Rotate, Command::Rotate)
                        | (crate::modal::Mode::Scale, Command::Scale)
                        | (crate::modal::Mode::Mirror, Command::Mirror)
                        | (crate::modal::Mode::Offset, Command::Offset)
                )
            });
        Item::new(format!("cmd:{c:?}"), label)
            .key(c.shortcut())
            .enabled(enabled)
            .icon(command_icon(c))
            .checked(running)
    }

    /// The items of a menu or dropdown, by its key.
    /// A menu's items, each command in one menu only: entries that came
    /// into two or three menus over time are kept where they belong (Levels
    /// in Create, Types in Materials, styles and marks in Annotation,
    /// selecting in Select, sheets and schedules in View).
    pub(super) fn menu_items(&self, key: &str) -> Vec<Item> {
        let mut items = self.menu_items_all(key);
        let drop: &[&str] = match key {
            "menu:File" => &["levels", "styles", "marks", "new.sheet", "new.schedule"],
            "menu:View" => &["levels"],
            "menu:Create" => &["types.browser"],
            "menu:Edit" => &["cmd:SelectAll", "cmd:SelectNone", "similar"],
            "menu:Window" => &["open"],
            _ => &[],
        };
        if !drop.is_empty() {
            prune(&mut items, drop);
        }
        // in View's submenus: what View has at its top already
        if key == "menu:View" {
            for it in items.iter_mut() {
                if let Item::Sub {
                    label, items: sub, ..
                } = it
                {
                    if label == "3D view visibility" {
                        prune(sub, &["xray", "plan3d", "ground.grid"]);
                    }
                }
            }
        }
        items
    }

    fn menu_items_all(&self, key: &str) -> Vec<Item> {
        if let Some(items) = self.area_menu(key) {
            return items;
        }
        // a group of the folded browser's rail: its items, to pick (MU29)
        if let Some(group) = key.strip_prefix("rail:") {
            let state = self.left_state();
            let Some(g) = state["groups"]
                .as_array()
                .and_then(|gs| gs.iter().find(|g| g["key"].as_str() == Some(group)))
            else {
                return vec![];
            };
            let mut items = vec![];
            for r in g["rows"].as_array().into_iter().flatten().take(60) {
                items.push(
                    Item::new(
                        format!("railpick:{}", r["id"].as_str().unwrap_or("")),
                        r["name"].as_str().unwrap_or(""),
                    )
                    .icon(crate::svgicon::named(r["icon"].as_str().unwrap_or("")))
                    .checked(r["sel"].as_bool().unwrap_or(false)),
                );
            }
            return items;
        }
        match key {
            "menu:Volumen" => self.app_menu(),
            "units.menu" => self.unit_items(),
            "select.menu" => self.select_menu_items(),
            "sweep.library" => self.sweep_library_items(),
            "beam.corner" => creabim_core::members::BeamCorner::ALL
                .iter()
                .map(|c| {
                    Item::new(format!("beam.corner:{}", c.label()), c.label())
                        .icon(c.icon())
                        .hint(c.hint())
                        .checked(*c == self.plan.members.beam_corner)
                })
                .collect(),
            "railing.library" => self.library_items(
                "railing.lib",
                self.plan.members.railing_section.clone(),
                Some("Its own: a square bar"),
            ),
            "column.library" => self.library_items(
                "column.lib",
                self.plan.members.column_section.clone(),
                Some("Its own: square or round"),
            ),
            "beam.library" => self.library_items(
                "beam.lib",
                self.plan.members.beam_section.clone(),
                Some("Its own: width × depth"),
            ),
            "extrusion.library" => self.extrusion_library_items(),
            "menu:File" => self.file_menu(),
            "menu:Edit" => self.edit_menu(),
            "menu:View" => self.view_menu(),
            "menu:Materials" => self.materials_menu(),
            "menu:Help" => self.help_menu(),
            "menu:Window" => self.window_menu(),
            "menu:Create" => self.create_menu(),
            "menu:Disegna" => self.draw_menu_part(0),
            "menu:Modifica" => self.draw_menu_part(1),
            "menu:Strumenti" => self.draw_menu_part(2),
            "menu:Select" => self.select_bar_menu(),
            "menu:Annotation" => self.annotation_menu(),
            // the current layer, picked from the Home tab
            "layers.current" => {
                let table = creabim_core::detail::layers(self.doc.model());
                let cur = self.plan.details.layer.clone();
                let mut items =
                    vec![Item::new("detail.layer:0", "0 (no layer)").checked(cur.is_none())];
                for (i, depth) in table.tree() {
                    let l = &table.layers[i];
                    let mut tags = String::new();
                    if l.hidden {
                        tags.push_str("  · off");
                    }
                    if l.locked {
                        tags.push_str("  · locked");
                    }
                    items.push(
                        Item::new(
                            format!("detail.layer:{}", i + 1),
                            format!("{}{}{}", "    ".repeat(depth), l.name, tags),
                        )
                        .checked(cur.as_deref() == Some(l.name.as_str())),
                    );
                }
                items.push(Item::Separator);
                items.push(Item::new("layers.manager", "Layer properties…").icon("layers"));
                items
            }
            "tab:schedules" => schedule_items(),
            "tab:ifc" => vec![
                Item::new("open", "Open an IFC file…").icon("folder-open"),
                Item::Separator,
                Item::new("export.ifc4", "Export IFC4 (.ifc)…").icon("upload"),
                Item::new("export.ifcx", "Export IFC5 (.ifcx, alpha)…").icon("upload"),
            ],
            "underlay" => self.underlay_items(),
            "keeponly" => self.keep_only_items(),
            "render3d" => self.render_items(),
            "viewstyle" => self.view_style_items(),
            "wall.location" => self.wall_location_items(),
            "type.tool" => self.tool_type_items(),
            "palette" => self.palette_items(),
            "look" => crate::camera::Look::ALL
                .iter()
                .enumerate()
                .map(|(i, l)| {
                    // a cube with the face looked at filled (MU29)
                    let icon = match l.label() {
                        "Top" => "look-top",
                        "Bottom" => "look-bottom",
                        "Front" => "look-front",
                        "Back" => "look-back",
                        "Right" => "look-right",
                        "Left" => "look-left",
                        _ => "look-iso",
                    };
                    Item::new(format!("nav.look:{i}"), l.label()).icon(icon)
                })
                .collect(),
            "views" => {
                let mut items = vec![];
                let model = self.doc.model();
                for (g, ids) in crate::browser::view_groups(model) {
                    items.push(Item::Header(g.title().into()));
                    for id in ids {
                        let Some(e) = model.get(id) else { continue };
                        items.push(
                            Item::new(format!("view:{}", id.0), e.name.clone())
                                .checked(self.active_view == Some(id))
                                .icon(icon_name(Icon::of(e))),
                        );
                    }
                }
                let sheets = self.sheet_list();
                if !sheets.is_empty() {
                    items.push(Item::Header("Sheets".into()));
                }
                for (id, name) in sheets {
                    items.push(
                        Item::new(format!("view:{}", id.0), name)
                            .checked(self.active_view == Some(id))
                            .icon("file-text"),
                    );
                }
                items
            }
            "placeview" => {
                let Some(sheet) = self.active_view.filter(|id| self.is_sheet(*id)) else {
                    return vec![];
                };
                let placed: Vec<ElementId> = self
                    .doc
                    .model()
                    .iter()
                    .filter_map(|e| match &e.kind {
                        ElementKind::Viewport(vp) if vp.sheet == sheet => Some(vp.view),
                        _ => None,
                    })
                    .collect();
                self.views()
                    .into_iter()
                    .map(|(id, name, _)| {
                        let label = if placed.contains(&id) {
                            format!("{name} (placed)")
                        } else {
                            name
                        };
                        Item::new(format!("place:{}", id.0), label)
                    })
                    .collect()
            }
            "context" => {
                let n = self.selection.len();
                let ctx = |c: Command| match self.cmd_item(c) {
                    Item::Action {
                        label,
                        shortcut,
                        enabled,
                        icon,
                        ..
                    } => Item::new(format!("ctx:{c:?}"), label)
                        .key(shortcut)
                        .enabled(enabled)
                        .icon(icon),
                    other => other,
                };
                let mut items = vec![];
                if n > 0 {
                    items.push(Item::Header(match n {
                        1 => "1 selected".into(),
                        n => format!("{n} selected"),
                    }));
                    // a view placed on a sheet: its scale first
                    let placed = self.selection.active.and_then(|id| {
                        match &self.doc.model().get(id)?.kind {
                            ElementKind::Viewport(vp) => Some(vp.view),
                            _ => None,
                        }
                    });
                    if let Some(view) = placed.filter(|_| n == 1) {
                        let scale = self.view(view).map_or(0.0, |v| v.paper_scale());
                        if self
                            .view(view)
                            .is_some_and(|v| !matches!(v.kind, ViewKind::Schedule { .. }))
                        {
                            items.push(
                                Item::sub(
                                    format!("Scale 1:{scale:.0}"),
                                    self.viewport_scale_items(view),
                                )
                                .icon("ruler"),
                            );
                        }
                        items.push(
                            Item::new(format!("view:{}", view.0), "Open the view itself")
                                .icon("map"),
                        );
                        items.push(Item::Separator);
                    }
                    // cutting it up first, where they are found (MU39): Split
                    // for anything, Divide for what has a length
                    items.push(Item::new("split", "Split…").icon("split").hint(
                        "Cut it along a guide, a line or two points you click; keep the side you click",
                    ));
                    if self.selection.active.is_some_and(|id| {
                        creabim_core::divide::span(self.doc.model(), id).is_some()
                    }) {
                        items.push(
                            Item::new("divide", "Divide…")
                                .icon("mod-array")
                                .hint("Into parts along it, up it or both: cuts, guides or copies"),
                        );
                    }
                    items.push(Item::Separator);
                    // AutoCAD's Add Selected: draw another like it
                    items.push(
                        Item::new("addselected", "Add selected (create one like it)")
                            .icon("plus")
                            .hint("Starts the command that draws this kind of object, with its type, layer and line type"),
                    );
                    items.extend(self.wall_menu_items());
                    items.extend(self.join_menu_items());
                    items.extend(self.level_menu_items());
                    for group in [
                        &[
                            Command::Move,
                            Command::Rotate,
                            Command::Scale,
                            Command::Mirror,
                            Command::Offset,
                            Command::Duplicate,
                        ][..],
                        &[Command::Copy, Command::Cut, Command::Delete],
                        &[Command::Hide, Command::Isolate],
                    ] {
                        items.extend(group.iter().map(|c| ctx(*c)));
                        items.push(Item::Separator);
                    }
                    if !self.shell.context_3d {
                        items.push(align_item());
                        items.push(Item::Separator);
                    }
                    items.extend(self.hide_in_view_items(self.shell.context_3d));
                    items.extend(self.similar_items());
                    items.push(Item::Separator);
                }
                items.extend([
                    ctx(Command::Paste),
                    ctx(Command::ShowAll),
                    Item::Separator,
                    ctx(Command::SelectAll),
                ]);
                if n > 0 {
                    items.push(ctx(Command::SelectNone));
                }
                items.push(Item::Separator);
                items.push(ctx(Command::CursorHere));
                items.push(ctx(Command::WorkplaneHere));
                items
            }
            "pivot" => {
                let mut items: Vec<Item> = crate::modal::Pivot::ALL
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        Item::new(format!("pivot:{i}"), p.label()).checked(self.plan.pivot == *p)
                    })
                    .collect();
                items.push(Item::Separator);
                items.push(
                    Item::new("cursor.clear", "Clear the pivot cursor")
                        .enabled(self.plan.cursor.is_some()),
                );
                items
            }
            "workplane" => {
                let mut items = vec![
                    Item::new("wp.level", "Level (follows the plan)")
                        .checked(self.workplane.is_none()),
                    Item::new("wp.face", "Pick a face…").icon("square-dashed-mouse-pointer"),
                    Item::new("wp.points", "Through three points…").icon("spline"),
                ];
                if let Some((_, z)) = self.work_level() {
                    items.push(
                        Item::new("wp.offset", "Level plane you can offset")
                            .icon("level-offset")
                            .hint(format!(
                                "A plane at {} to slide up and down",
                                crate::units::elevation(z)
                            )),
                    );
                }
                items
            }
            "step" => self.step_items(),
            "snaps" => {
                let mut s = self.plan.snap;
                let mut items = vec![
                    Item::new("snap.on", "Object snap")
                        .key("F3")
                        .checked(s.on)
                        .keep_open()
                        .hint("OSNAP: hold Alt while picking to suspend snaps for a moment"),
                    Item::Separator,
                ];
                const ICONS: [&str; 14] = [
                    "snap-endpoint",
                    "snap-midpoint",
                    "snap-centre",
                    "snap-centre",
                    "snap-nearest",
                    "snap-quadrant",
                    "snap-intersection",
                    "snap-track",
                    "square",
                    "snap-perpendicular",
                    "snap-centre",
                    "snap-nearest",
                    "snap-intersection",
                    "slash",
                ];
                for (i, (label, v)) in s.switches().into_iter().enumerate() {
                    items.push(
                        Item::new(format!("snap:{i}"), label)
                            .checked(*v)
                            .icon(ICONS.get(i).copied().unwrap_or(""))
                            .keep_open()
                            .enabled(self.plan.snap.on),
                    );
                }
                items.push(Item::Separator);
                items.push(Item::new("snap.all", "Select all").keep_open());
                items.push(Item::new("snap.none", "Clear all").keep_open());
                items.push(Item::Separator);
                let mut extras = vec![];
                for (i, (label, v)) in s.extras().into_iter().enumerate() {
                    extras.push(
                        Item::new(format!("snapx:{i}"), label)
                            .checked(*v)
                            .keep_open(),
                    );
                }
                items.push(Item::sub("Volumen's own snaps", extras).icon("hash"));
                // every edge at its even parts (MU34 B1): the nodes
                let now = crate::snaps::divisions();
                let mut div = vec![Item::new("snap.div:0", "Off").checked(now == 0)];
                for n in [3u8, 4, 5, 6, 8, 10] {
                    div.push(
                        Item::new(format!("snap.div:{n}"), format!("{n} parts")).checked(now == n),
                    );
                }
                items.push(Item::sub(
                    if now == 0 {
                        "Nodes on edges: off".to_string()
                    } else {
                        format!("Nodes on edges: {now} parts")
                    },
                    div,
                ));
                items.push(Item::Separator);
                items.push(
                    Item::new("osnap.settings", "Object snap settings…")
                        .icon("settings")
                        .hint("DSETTINGS: the object snaps, polar tracking and AutoSnap's marker"),
                );
                items
            }
            "polar" => {
                let mut items = vec![
                    Item::new("snap.polar", "Polar tracking")
                        .key("F10")
                        .checked(self.plan.snap.axis)
                        .keep_open(),
                    Item::Separator,
                    Item::Header("Increment angle".into()),
                ];
                for a in [90.0, 45.0, 30.0, 22.5, 18.0, 15.0, 10.0, 5.0] {
                    items.push(
                        Item::new(format!("polar.angle:{a}"), format!("{a}°")).checked(
                            self.plan.snap.axis && (self.plan.guide_step - a).abs() < 1e-6,
                        ),
                    );
                }
                items.push(Item::Separator);
                items.push(Item::new("osnap.settings", "Tracking settings…").icon("settings"));
                items
            }
            // Shift + right-click in a drawing: one snap for the next point
            "osnapmenu" => {
                let mut s = self.plan.snap;
                let mut items = vec![Item::Header("Object snap for the next point".into())];
                for (i, (label, _)) in s.switches().into_iter().enumerate() {
                    items.push(Item::new(format!("osnap.once:{i}"), label));
                }
                items.push(Item::Separator);
                items.push(Item::new("osnap.once:none", "None"));
                items.push(Item::Separator);
                items.push(Item::new("osnap.settings", "Osnap settings…").icon("settings"));
                items
            }
            key => self
                .drafting_menu(key)
                .or_else(|| self.grid_vis_menu(key))
                .unwrap_or_default(),
        }
    }

    fn file_menu(&self) -> Vec<Item> {
        let mut recent: Vec<Item> = self
            .recent
            .files
            .iter()
            .enumerate()
            .map(|(i, f)| Item::new(format!("recent:{i}"), file_label(f)).hint(f.clone()))
            .collect();
        if !recent.is_empty() {
            recent.push(Item::Separator);
            recent.push(Item::new("recent.clear", "Clear the list"));
        }
        let mut items = vec![
            Item::new("new.project", "New project…")
                .key("Ctrl+N")
                .icon("file-plus")
                .hint("Start empty or from the starter house, or open a sample made for learning"),
            Item::new("new.sheet", "New sheet").icon("file-text"),
            Item::sub("New schedule", schedule_items()).icon("table-2"),
            Item::Separator,
            Item::new("open", "Open…")
                .key("Ctrl+O")
                .icon("folder-open")
                .hint("Open a .creabim, .ifc or .ifcx file; a .dxf goes under the plan shown. Other files (.blend, .FCStd) are linked into this project."),
            Item::sub("Open recent", recent).icon("folder"),
            Item::new("import.dxf", "Import DXF…")
                .icon("underlay")
                .hint("A CAD drawing (DXF) under the plan shown, to trace over; EXPLODE turns it into drafting lines. A DWG: save it as DXF first."),
        ];
        if self.shell.web.is_none() {
            items.push(
                Item::new("open.path", "Open the path in the File box")
                    .icon("folder-open")
                    .hint("For typing or pasting a path instead of browsing."),
            );
        }
        items.extend([
            Item::new("save", "Save")
                .key("Ctrl+S")
                .icon("save")
                .hint("Save as a .creabim project file, with its undo history."),
            Item::new("saveas", "Save as…").icon("save"),
            Item::Separator,
            Item::Header("Project".into()),
            Item::new("units", "Project units…")
                .icon("units")
                .hint("Metric or imperial: how lengths are shown and typed, in dimensions, schedules and on sheets"),
            Item::new("levels", "Levels…")
                .icon("level")
                .hint("Add, duplicate, rename, move and delete levels"),
            Item::new("marks", "Mark numbering…")
                .icon("tag")
                .hint("How doors, windows and other elements are numbered: prefixes, digits, level-based marks, order. Renumber, and check for marks used twice."),
            Item::new("graphicstyles", "Graphic styles…")
                .icon("align-left")
                .hint("Style packs: pens by scale, object styles, hatch patterns and view templates. Load an office's pack to restyle every drawing."),
            Item::new("styles", "Annotation styles…")
                .icon("anno-styles")
                .hint("Named styles for dimensions, notes and tags: text, ends, tag shape, colour"),
            Item::new("templates", "Sheet templates…")
                .icon("sheet-template")
                .hint("Title blocks for sheets: change the built-in one, or import one from DXF, SVG or another project"),
            Item::Separator,
            Item::Header("Linked files".into()),
            Item::new("link", "Import and link…")
                .icon("link")
                .hint("Bring in the objects of a .blend or .FCStd file. Saving it in Blender or FreeCAD updates them here."),
            Item::new("live", "Reload linked files when saved").checked(self.live_reload),
        ]);
        if self.import_report.is_some() {
            items.push(
                Item::new("import.report", "Import report")
                    .icon("file-text")
                    .hint("What the last IFC import brought in as native elements and as meshes, and why, element by element. It can be copied."),
            );
        }
        let linked = crate::files::linked_files(self.doc.model());
        if !linked.is_empty() {
            items.push(
                Item::sub(
                    "Reload a linked file",
                    linked
                        .iter()
                        .enumerate()
                        .map(|(i, f)| Item::new(format!("reload:{i}"), file_label(f)))
                        .collect(),
                )
                .icon("refresh-cw"),
            );
        }
        items.extend([
            Item::Separator,
            Item::Header("Export".into()),
            Item::new("export.ifc4", "IFC4 (.ifc)").icon("upload"),
            Item::new("export.ifcx", "IFC5 (.ifcx, alpha)")
                .icon("upload")
                .hint("The new JSON-based IFC. Its schema is still an alpha, so other tools may not read it yet."),
            Item::new("export.glb", "glTF (.glb) for Blender")
                .icon("box")
                .hint("Every element as a mesh with its Volumen id, so edits saved in Blender come back to the same elements."),
            Item::new("export.fcstd", "FreeCAD (.FCStd)")
                .icon("freecad")
                .hint("Every element as a solid with its BIM type and Volumen id; open it in FreeCAD, edit, save, and link it back."),
            Item::new("export.pdf", "Sheets as PDF").icon("file-text"),
            Item::new("export.svg", "This view or sheet as SVG").icon("file"),
            Item::new("export.dxf", "This view or sheet as DXF")
                .icon("file")
                .hint("For CAD programs: a view full size in millimetres, a sheet in paper millimetres, with line weights as layers."),
            Item::new("export.xlsx", "Schedules to Excel (.xlsx)")
                .icon("table-2")
                .hint("A summary, then a sheet for each schedule, with numbers as numbers so the spreadsheet can sum them."),
        ]);
        items
    }

    fn edit_menu(&self) -> Vec<Item> {
        let mut items = vec![];
        for group in [
            &[Command::Undo, Command::Redo][..],
            &[
                Command::Move,
                Command::Rotate,
                Command::Scale,
                Command::Mirror,
                Command::Offset,
                Command::Duplicate,
            ],
            &[Command::Copy, Command::Cut, Command::Paste, Command::Delete],
            &[Command::SelectAll, Command::SelectNone],
            &[Command::Hide, Command::Isolate, Command::ShowAll],
        ] {
            items.extend(group.iter().map(|c| self.cmd_item(*c)));
            if group.contains(&Command::SelectNone) {
                items.extend(self.similar_items());
            }
            if group.contains(&Command::Paste) {
                items.push(
                    Item::sub("Paste aligned to level", self.paste_level_items())
                        .icon("copy-levels"),
                );
            }
            // cutting up, after the edits (MU39): found in the menu and by
            // typing, not only on a right-click
            if group.contains(&Command::Duplicate) {
                let some = !self.selection.is_empty();
                let span = self
                    .selection
                    .active
                    .is_some_and(|id| creabim_core::divide::span(self.doc.model(), id).is_some());
                items.push(
                    Item::new("split", "Split…")
                        .icon("split")
                        .enabled(some)
                        .hint("Cut the selection along a guide, a line or two points; keep the side you click"),
                );
                items.push(
                    Item::new("divide", "Divide…")
                        .icon("mod-array")
                        .enabled(span)
                        .hint("Into parts along it, up it or both: cuts, guides or copies"),
                );
            }
            items.push(Item::Separator);
        }
        let levels = self.level_menu_items();
        if !levels.is_empty() {
            items.extend(levels);
            items.push(Item::Separator);
        }
        items.push(align_item());
        items.push(Item::Separator);
        let mut pivot = self.menu_items("pivot");
        pivot.insert(0, Item::Header("Rotate and scale about".into()));
        items.push(Item::sub("Pivot", pivot).icon("crosshair"));
        items
    }

    /// Everything that can be placed or made, by kind, as in the tool
    /// palette, with the views and sheets the File menu can also make.
    /// Disegna: AutoCAD's drawing and editing commands, in Italian, each
    /// with its alias; they run on the command line.
    /// The AutoCAD menus, each its own: Disegna (0), Modifica (1) and
    /// Strumenti (2), split from one list at their headers.
    fn draw_menu_part(&self, part: usize) -> Vec<Item> {
        let all = self.draw_menu();
        let mut parts: Vec<Vec<Item>> = vec![vec![]];
        for it in all {
            match &it {
                Item::Header(h) if h == "Modifica" || h == "Strumenti" => parts.push(vec![]),
                _ => {}
            }
            parts.last_mut().expect("one").push(it);
        }
        let mut out = parts.into_iter().nth(part).unwrap_or_default();
        // no header of its own on top, nor a separator at the end
        if matches!(out.first(), Some(Item::Header(_))) {
            out.remove(0);
        }
        while matches!(out.last(), Some(Item::Separator)) {
            out.pop();
        }
        out
    }

    fn draw_menu(&self) -> Vec<Item> {
        let c = |cmd: &str, label: &str, key: &'static str, icon: &'static str| {
            Item::new(format!("cmdline:{cmd}"), label)
                .key(key)
                .icon(icon)
        };
        vec![
            Item::Header("Disegno".into()),
            c("LINE", "Linea", "L", "slash"),
            c("PLINE", "Polilinea", "PL", "spline"),
            c("XLINE", "Linea di costruzione", "XL", "guides"),
            Item::sub(
                "Cerchio",
                vec![
                    c("CIRCLE", "Centro, raggio", "C", "circle"),
                    c("CIRCLE 2P", "2 punti", "", "circle"),
                    c("CIRCLE 3P", "3 punti", "", "circle"),
                    c("CIRCLE TTR", "Tangente, tangente, raggio", "", "circle"),
                ],
            )
            .icon("circle"),
            Item::sub(
                "Arco",
                vec![
                    c("ARC", "3 punti", "A", "arc-length"),
                    c("ARC C", "Inizio, centro, fine", "", "arc-length"),
                ],
            )
            .icon("arc-length"),
            c("RECTANG", "Rettangolo", "REC", "rectangle-horizontal"),
            c("POLYGON", "Poligono", "POL", "diamond"),
            c("ELLIPSE", "Ellisse", "EL", "ellipse"),
            c("SPLINE", "Spline", "SPL", "spline"),
            c("DONUT", "Ciambella", "DO", "circle-dot"),
            c("POINT", "Punto", "PO", "circle-dot"),
            c("HATCH", "Tratteggio", "H", "hash"),
            c("TEXT", "Testo", "T", "text-tool"),
            Item::sub(
                "Quota",
                vec![
                    c("DIMLINEAR", "Lineare", "DLI", "dimension"),
                    c("DIMANGULAR", "Angolare", "DAN", "angle"),
                    c("DIMRADIUS", "Raggio", "DRA", "radius"),
                    c("DIMDIAMETER", "Diametro", "DDI", "diameter"),
                ],
            )
            .icon("ruler"),
            c("BLOCK", "Crea blocco", "B", "box"),
            c("NORTH", "Nord", "", "north-arrow"),
            c("NORTHDIR", "Direzione del nord", "", "north-arrow"),
            Item::Separator,
            Item::Header("Modifica".into()),
            c("ERASE", "Cancella", "E", "trash-2"),
            c("MOVE", "Sposta", "M", "move"),
            c("COPY", "Copia", "CO", "copy"),
            c("ROTATE", "Ruota", "RO", "rotate-cw"),
            c("MIRROR", "Specchio", "MI", "flip-horizontal-2"),
            c("SCALE", "Scala", "SC", "scaling"),
            c("TRIM", "Taglia", "TR", "scissors"),
            c("EXTEND", "Estendi", "EX", "arrow-right"),
            c("FILLET", "Raccordo", "F", "corner-down-right"),
            c("CHAMFER", "Cima", "CHA", "corner-down-right"),
            c("OFFSET", "Offset", "O", "offset"),
            Item::sub(
                "Serie",
                vec![
                    c("ARRAY", "Rettangolare", "AR", "grid-3x3"),
                    c("ARRAYPOLAR", "Polare", "", "rotate-cw"),
                ],
            )
            .icon("grid-3x3"),
            c("STRETCH", "Stira", "S", "move"),
            c("LENGTHEN", "Allunga", "LEN", "arrow-right"),
            c("BREAK", "Spezza", "BR", "scissors"),
            c("BREAKATPOINT", "Spezza in un punto", "", "scissors"),
            c("JOIN", "Unisci", "J", "link"),
            c("MATCHPROP", "Copia proprietà", "MA", "palette"),
            c("DIVIDE", "Dividi", "DIV", "ruler"),
            c("MEASURE", "Misura", "ME", "ruler"),
            c("EXPLODE", "Esplodi", "X", "box"),
            Item::Separator,
            Item::Header("Strumenti".into()),
            c("DIST", "Distanza", "DI", "ruler"),
            c("AREA", "Area", "AA", "square"),
            c("ID", "Coordinate di un punto", "ID", "crosshair"),
            Item::sub(
                "Zoom",
                vec![
                    c("ZOOM E", "Estensioni", "Z E", "maximize-2"),
                    c("ZOOM A", "Tutto", "Z A", "maximize-2"),
                    c("ZOOM W", "Finestra", "Z W", "zoom-in"),
                    c("ZOOM P", "Precedente", "Z P", "zoom-out"),
                ],
            )
            .icon("zoom-in"),
            Item::sub(
                "UCS",
                vec![
                    c("UCS", "Per origine e asse X", "UCS", "axis-3d"),
                    c("UCS W", "Globale (WCS)", "UCS W", "axis-3d"),
                    c("UCS P", "Precedente", "UCS P", "undo-2"),
                    c("UCS OB", "Allinea a un oggetto", "UCS OB", "slash"),
                    c("UCS Z", "Ruota attorno a Z", "UCS Z", "rotate-cw"),
                    c("UCS V", "Parallelo alla vista", "UCS V", "frame"),
                    c("UCS S", "Salva con nome", "UCS S", "save"),
                    c("UCSMAN", "Gestione UCS…", "UC", "settings"),
                    Item::Separator,
                    c("PLAN", "Pianta allineata all'UCS", "PLAN", "rotate-3d"),
                    c("PLAN W", "Pianta del WCS", "PLAN W", "rotate-3d"),
                    Item::new("cmdline:UCSICON toggle", "Icona UCS")
                        .checked(self.plan.ucs_icon)
                        .icon("move"),
                ],
            )
            .icon("axis-3d"),
            c("LAYER", "Layer", "LA", "layers"),
            c("OSNAP", "Impostazioni snap", "OS", "settings"),
            Item::new("cmdline:toggle", "Riga di comando")
                .checked(self.shell.settings.command_line)
                .hint("On, typing in a drawing goes to the command line, as in AutoCAD"),
        ]
    }

    /// The tools of the Create menu's groups, as the View and Annotation
    /// menus take theirs (views, annotation) from it.
    fn tool_group_items(&self, group: u8) -> Vec<Item> {
        Tool::ALL
            .iter()
            .enumerate()
            .filter(|(_, t)| tool_group(**t) == group)
            .map(|(i, t)| {
                Item::new(format!("tool:{i}"), t.label())
                    .icon(tool_icon(*t))
                    .hint(t.hint())
            })
            .collect()
    }

    /// Annotation: dimensions, tags, notes, details and their styles.
    fn annotation_menu(&self) -> Vec<Item> {
        let mut items = vec![Item::Header("Annotation".into())];
        items.extend(self.tool_group_items(3));
        items.push(Item::Separator);
        items.push(Item::new("tag.all", "Tag all").icon("tags").hint(
            "Tag every door, window, fixture and room in the view that has no tag yet (Shift+T)",
        ));
        items.push(Item::new("styles", "Annotation styles…").icon("anno-styles"));
        items.push(Item::new("marks", "Mark numbering…").icon("hash"));
        items.push(Item::new("view.north", "North arrow").icon("north-arrow"));
        items
    }

    /// Select, as its own menu: all, none, invert, the box's shape and how
    /// it combines, by type, similar.
    /// The open projects, to pick the one shown (phase E).
    fn window_menu(&self) -> Vec<Item> {
        let mut items = vec![Item::Header("Open projects".into())];
        for (i, (name, unsaved)) in self.open_projects().into_iter().enumerate() {
            let label = if unsaved { format!("{name} *") } else { name };
            items.push(
                Item::new(format!("window:{i}"), label)
                    .icon("file-text")
                    .checked(i == 0),
            );
        }
        items.push(Item::Separator);
        items.push(
            Item::new("window.next", "Next project")
                .icon("arrow-right")
                .key("Ctrl+Tab")
                .hint("Show the next open project"),
        );
        items.push(Item::new("new.empty", "New project").icon("file-plus"));
        items.push(Item::new("open", "Open…").icon("folder-open").key("Ctrl+O"));
        items.push(Item::Separator);
        items.push(
            Item::new("window.close", "Close this project")
                .icon("x")
                .hint("Close the project shown; the others stay open"),
        );
        if self.unsaved() {
            items.push(
                Item::new("window.close:discard", "Close without saving")
                    .icon("trash-2")
                    .hint("Close the project shown and lose its unsaved changes"),
            );
        }
        items
    }

    fn select_bar_menu(&self) -> Vec<Item> {
        use crate::boxsel::Combine as C;
        let mut items = self.select_menu_items();
        let how = crate::boxsel::combine();
        items.push(Item::Separator);
        items.push(Item::Header("A box or a click".into()));
        for (i, (c, label, icon)) in [
            (C::New, "New selection", "sel-new"),
            (C::Add, "Add to it (Shift)", "sel-add"),
            (C::Subtract, "Take from it (Ctrl)", "sel-sub"),
            (C::Invert, "Invert what it takes", "sel-invert"),
            (C::Intersect, "Keep what both hold", "sel-intersect"),
        ]
        .into_iter()
        .enumerate()
        {
            items.push(
                Item::new(format!("sel.combine:{i}"), label)
                    .icon(icon)
                    .checked(how == c)
                    .keep_open(),
            );
        }
        if self.plan.edit.is_some() {
            let k = crate::handles::pick();
            items.push(Item::Separator);
            items.push(Item::Header("In Edit mode".into()));
            items.push(Item::new("sel.pick:1", "Points").key("1").checked(k == 1));
            items.push(Item::new("sel.pick:2", "Edges").key("2").checked(k == 2));
            items.push(Item::new("sel.pick:3", "Faces").key("3").checked(k == 3));
        }
        items
    }

    fn create_menu(&self) -> Vec<Item> {
        let mut items = vec![];
        // views are in View, annotation in Annotation
        for (group, title) in [(1, "Building elements"), (5, "Site"), (4, "Sketching")] {
            items.push(Item::Header(title.into()));
            for (i, t) in Tool::ALL.iter().enumerate() {
                if tool_group(*t) == group {
                    items.push(
                        Item::new(format!("tool:{i}"), t.label())
                            .icon(tool_icon(*t))
                            .hint(t.hint()),
                    );
                }
            }
            if group == 1 {
                items.push(
                    Item::new("tool.curtain", "Curtain wall")
                        .icon("curtain-wall")
                        .hint("The Wall tool drawing a curtain wall type: mullions and glass on a grid"),
                );
                items.push(
                    Item::new("tool.screen", "Screen wall")
                        .icon("screen-wall")
                        .hint("The Wall tool drawing a screen wall type: breeze blocks, louvres or a lattice"),
                );
                items.push(
                    Item::new("catalogue", "Catalogue…")
                        .icon("sofa")
                        .hint("Furniture and fixtures to place: bathroom, kitchen, living, dining, bedroom and office, and your own from Blender, FreeCAD or glTF"),
                );
                items.push(
                    Item::new("types.browser", "Types…")
                        .icon("element-types")
                        .hint(
                            "Wall, curtain wall, door, window, slab, roof, column, beam and object types",
                        ),
                );
                items.push(
                    Item::new("rooms.fromnotes", "Rooms from room notes")
                        .icon("room")
                        .hint("Turn room labels written as notes (a name over an area) into rooms with tags, wherever walls close them off"),
                );
                items.push(
                    Item::new("check.doorways", "Check doorways")
                        .icon("door-open")
                        .hint("List and select the furniture and fixtures standing in a doorway, a window or a door's swing"),
                );
                items.push(
                    Item::new("check.layers", "Check layer joins")
                        .icon("layers")
                        .hint("List and select the walls with a layer held back from a join (a gap) or run on into the wall it meets (an overlap)"),
                );
                items.push(
                    Item::new("level.add", "Level above the top one")
                        .icon("level")
                        .hint("A new level one storey up, with its floor plan"),
                );
                items.push(
                    Item::new("levels", "Levels…")
                        .icon("level")
                        .hint("Add, duplicate, rename, move and delete levels"),
                );
            }
            if group == 5 {
                items.push(
                    Item::new("catalogue.entourage", "Cars and people…")
                        .icon("car")
                        .hint("Entourage from the catalogue: a car, people, for scale"),
                );
            }
        }
        items
    }

    /// Every action of the menus in one list, with its menu path, for the
    /// command palette.
    fn palette_items(&self) -> Vec<Item> {
        fn flatten(items: Vec<Item>, path: &str, out: &mut Vec<Item>) {
            for item in items {
                match item {
                    Item::Action {
                        id,
                        label,
                        shortcut,
                        hint,
                        enabled,
                        icon,
                        ..
                    } if enabled
                        && !out
                            .iter()
                            .any(|o| matches!(o, Item::Action { id: i, .. } if *i == id)) =>
                    {
                        out.push(
                            Item::new(id, format!("{path}{label}"))
                                .key(shortcut)
                                .hint(hint)
                                .icon(icon),
                        )
                    }
                    Item::Sub { label, items, .. } => {
                        flatten(items, &format!("{path}{label} › "), out)
                    }
                    _ => {}
                }
            }
        }
        let mut out = vec![];
        flatten(self.create_menu(), "Create › ", &mut out);
        flatten(self.edit_menu(), "", &mut out);
        flatten(self.view_menu(), "View › ", &mut out);
        flatten(self.file_menu(), "File › ", &mut out);
        flatten(self.materials_menu(), "Materials › ", &mut out);
        flatten(self.help_menu(), "Help › ", &mut out);
        // what the tool tabs hold that the menus don't (MU39: Profiles, on
        // Manage, could not be found by typing)
        for (tab, name) in crate::tooltabs::TABS.iter().enumerate() {
            for e in crate::tooltabs::entries(tab) {
                use crate::tooltabs::Entry;
                match e {
                    Entry::Act {
                        id,
                        label,
                        icon,
                        hint,
                    } => flatten(
                        vec![Item::new(id, label).icon(icon).hint(hint)],
                        &format!("{name} › "),
                        &mut out,
                    ),
                    Entry::Menu { key, label, .. } => flatten(
                        self.menu_items(key),
                        &format!("{name} › {label} › "),
                        &mut out,
                    ),
                    Entry::Tool(_) | Entry::Sep | Entry::LayerCombo => {}
                }
            }
        }
        // every page of the guide, found by its title
        for (section, id, md) in crate::help::PAGES {
            let item = Item::new(format!("help:{id}"), crate::help::title(md))
                .icon("book-open")
                .hint(*section);
            flatten(vec![item], "Help › ", &mut out);
        }
        flatten(self.menu_items("views"), "Open › ", &mut out);
        // and the model's elements, by name: picking one selects and frames it
        for e in self.doc.model().iter() {
            if matches!(
                e.kind,
                ElementKind::Units(_) | ElementKind::View(_) | ElementKind::Sheet(_)
            ) {
                continue;
            }
            out.push(
                Item::new(
                    format!("find:{}", e.id.0),
                    format!("Find › {} › {}", group_title(&class_of(e)), e.name),
                )
                .icon(icon_name(Icon::of(e)))
                .hint("Select it and frame it in the 3D view"),
            );
        }
        out
    }

    /// How many elements the project has, leaving out its units, which
    /// every project has once.
    pub(super) fn element_count(&self) -> usize {
        self.doc
            .model()
            .iter()
            .filter(|e| !matches!(e.kind, ElementKind::Units(_)))
            .count()
    }

    /// The 3D view's navigation buttons.
    pub(super) fn nav_state(&self) -> Value {
        let b = |id: &str, icon: &str, hint: &str, on: bool| json!({"id": id, "icon": icon, "hint": hint, "on": on});
        let sel = self.selection.is_some();
        let mut fitsel = b("nav.fitsel", "scan", "Frame the selection (.)", false);
        fitsel["off"] = json!(!sel);
        json!({
            "theme": self.theme(),
            "popup": self.popup_key(),
            "buttons": [
                b("frame", "frame-all", "Frame all (Home)", false),
                fitsel,
                b("nav.orbitsel", "rotate-3d", "Orbit around the selection", self.orbit_selection),
                b("nav.zoomin", "zoom-in", "Zoom in", false),
                b("nav.zoomout", "zoom-out", "Zoom out", false),
                b("nav.ortho", if self.camera.ortho { "box" } else { "cuboid" },
                  if self.camera.ortho { "Orthographic: click for perspective" } else { "Perspective: click for orthographic" },
                  self.camera.ortho),
                b("ground.grid", "grid-3x3",
                  if self.shell.settings.ground_grid { "Ground grid shown: click to hide it" } else { "Ground grid hidden: click to show it" },
                  self.shell.settings.ground_grid),
                b("xray", "xray",
                  if self.shell.settings.xray { "X-ray on: click for solid surfaces (Alt+Z)" } else { "X-ray: see through walls, slabs and roofs to what is inside them (Alt+Z)" },
                  self.shell.settings.xray),
            ],
            "menus": [
                {"key": "vis3d", "icon": if self.vis3d.is_empty() { "eye" } else { "eye-off" },
                 "label": "Show", "on": !self.vis3d.is_empty(),
                 "hint": "What the 3D view shows: grids, annotation, guides, sketches and every category"},
                {"key": "render3d", "icon": self.shell.settings.render_3d.icon(), "label": "",
                 "hint": format!("How the 3D view draws: {}. Shaded, with edges, hidden line or wireframe", self.shell.settings.render_3d.label())},
            ],
            "look": {"key": "look", "hint": "Look from the top, a side or the corner"},
        })
    }

    /// The View menu: where the 2D view goes and how the 3D view looks,
    /// with the longer lists in submenus so it stays short.
    pub(super) fn view_menu(&self) -> Vec<Item> {
        let place = |p: PlanPlacement, i: u8, label: &str| {
            Item::new(format!("placement:{i}"), label).checked(self.placement == p)
        };
        let layout = self.area_menu("workspaces").unwrap_or_default();
        let now = ground_spacing(self.shell.settings.ground_grid_spacing);
        let custom = !GROUND_SPACINGS.iter().any(|s| (now - s).abs() < 1e-9);
        let mut ground = vec![Item::new("ground.grid", "Show the ground grid")
            .checked(self.shell.settings.ground_grid)
            .hint(
                "The grid on the working level (or the workplane), also on the 3D view's buttons",
            )];
        ground.push(Item::Separator);
        ground.push(Item::Header("Spacing".into()));
        ground.extend(GROUND_SPACINGS.iter().enumerate().map(|(i, s)| {
            Item::new(format!("ground.spacing:{i}"), format!("{s} m"))
                .checked((now - s).abs() < 1e-9)
                .keep_open()
        }));
        ground.push(
            Item::new(
                "ground.custom",
                if custom {
                    format!("Custom: {}…", crate::units::len(now))
                } else {
                    "Custom…".to_string()
                },
            )
            .checked(custom)
            .hint("Type any spacing, in the project's units"),
        );
        let mut camera = vec![
            Item::new("nav.orbitsel", "Orbit around the selection")
                .checked(self.orbit_selection)
                .hint(
                    "Orbiting swings round the selected elements instead of the middle of the view",
                ),
            Item::new("nav.ortho", "Orthographic")
                .checked(self.camera.ortho)
                .hint("Parallel projection, without perspective"),
            Item::new("nav.verticals", "Correct verticals")
                .checked(self.camera.verticals)
                .hint("Two-point perspective (keystone correction, as a shift lens): vertical edges stay vertical when the camera looks up or down"),
            Item::new("nav.camera", "Save as a camera")
                .icon("camera")
                .hint("A perspective view seen as the 3D window sees it now, kept under 3D views and shown in plans"),
            Item::new("nav.walk", "Explore on foot")
                .key("F5")
                .checked(self.walking)
                .hint("Walk through the model: W A S D or the arrows, Q and E down and up, Shift faster, a middle or right drag looks round"),
            Item::Separator,
            Item::Header("Look from".into()),
        ];
        camera.extend(self.menu_items("look"));
        let mut themes: Vec<Item> = Theme::ALL
            .into_iter()
            .map(|t| {
                Item::new(format!("theme:{}", t.id()), t.label())
                    .checked(self.shell.theme == t)
                    .keep_open()
            })
            .collect();
        themes.push(Item::Separator);
        themes.push(
            Item::new("theme.next", "Next theme")
                .key("Ctrl+Shift+T")
                .icon("palette"),
        );
        // the views to make, moved here from Create
        let mut make = vec![Item::Header("New view".into())];
        make.extend(self.tool_group_items(2));
        make.push(Item::new("new.sheet", "Sheet").icon("file-text"));
        make.push(Item::sub("Schedule", schedule_items()).icon("table-2"));
        make.push(Item::Separator);
        let rest = vec![
            Item::Header("2D view".into()),
            place(PlanPlacement::Docked, 0, "Docked beside 3D"),
            place(PlanPlacement::Window, 1, "In its own window"),
            place(PlanPlacement::Overlay, 2, "Overlaid in the 3D workspace"),
            place(PlanPlacement::Hidden, 3, "Hidden"),
            Item::sub("Workspace", layout).icon("workspace"),
            Item::new("plan3d", "Show the 2D view in 3D space").checked(self.plan_in_3d),
            Item::sub("Underlay", self.underlay_items())
                .icon("layers")
                .enabled(self.active_plan().is_some()),
            Item::new("levels", "Levels…").icon("level").hint(
                "Add, rename, move and delete levels, and make their floor plans, from any view",
            ),
            Item::Separator,
            Item::Header("3D view".into()),
            Item::new("frame", "Frame all")
                .key("Home")
                .icon("frame-all"),
            Item::new("nav.fitsel", "Frame the selection")
                .key(".")
                .icon("scan")
                .enabled(self.selection.is_some()),
            Item::sub(
                "3D view visibility",
                self.visibility_items(super::gridvis::VisTarget::Window3d),
            )
            .icon("eye"),
            Item::new("xray", "X-ray")
                .key("Alt+Z")
                .checked(self.shell.settings.xray)
                .icon("xray")
                .hint("Walls, slabs, roofs and masses see-through, so beams, columns and what is inside them show"),
            Item::sub("Render", self.render_items()).icon(self.shell.settings.render_3d.icon()),
            Item::sub("Crop boxes", self.crop_menu()).icon("crop-box"),
            Item::sub("Camera", camera).icon("axis-3d"),
            Item::sub("Ground grid", ground).icon("grid-3x3"),
            Item::Separator,
            Item::Header("Every view".into()),
            Item::new("guides.toggle", "Guides")
                .key("Shift+G")
                .checked(!self.shell.settings.guides_hidden)
                .icon("slash")
                .hint("Hide the guides in every view without deleting them, and bring them back"),
            Item::new("layers.manager", "Drafting layers…")
                .icon("layers")
                .hint("LAYER: the drafting layers as a tree, with sub-layers"),
            Item::new("view.grid", "Grid behind drawings")
                .checked(self.shell.settings.plan_grid)
                .icon("grid-3x3")
                .hint("The light grid behind plans, sections and details: off for plain paper"),
            Item::new("view.axes", "X and Y axes")
                .checked(self.shell.settings.axis_lines)
                .icon("move")
                .hint("The red X and green Y lines through the origin, in plans and in the 3D view"),
            Item::sub(
                "2D view visibility",
                self.vis_target(false)
                    .map(|t| self.visibility_items(t))
                    .unwrap_or_default(),
            )
            .icon("eye"),
            Item::Separator,
            Item::Header("Interface".into()),
            Item::sub("Theme", themes).icon("palette"),
            Item::new("palette", "Command palette")
                .key("Ctrl+K")
                .icon("search"),
            Item::new("ui.classic", "Classic panels")
                .checked(self.shell.classic)
                .hint("The plain built-in panels instead of the new interface"),
        ];
        make.extend(rest);
        make
    }

    /// The Step choices: Off, three in the project's units, and Custom.
    pub(super) fn step_items(&self) -> Vec<Item> {
        let s = self.plan.snap;
        let steps: &[u32] = if crate::units::get().is_imperial() {
            &crate::snaps::STEPS_IMPERIAL
        } else {
            &crate::snaps::STEPS_METRIC
        };
        let mut items = vec![
            Item::Header("Grid snap (Alt+S)".into()),
            Item::new("step.off", "Off: free")
                .checked(!s.increment)
                .hint("Points and drags go exactly where the pointer is; other snaps still catch them when near"),
        ];
        for um in steps {
            items.push(
                Item::new(format!("step:{um}"), crate::units::len(*um as f64 / 1e6))
                    .checked(s.increment && s.step_um == *um),
            );
        }
        let custom = s.increment && !steps.contains(&s.step_um);
        items.push(
            Item::new("step.custom", "Custom…")
                .checked(custom)
                .hint("Type any spacing: 25 mm, 1/4\", 2 cm"),
        );
        items.push(Item::Separator);
        items.push(
            Item::new(
                "marks.toggle",
                format!("Distance marks every {}", s.spacing_label()),
            )
            .checked(s.marks)
            .hint("While dragging, faint marks from where you grabbed; a mark holds the drag only when the pointer is near it"),
        );
        items
    }

    /// Open the Foundation plan, or make one first: a level 600 mm below the
    /// lowest, its plan showing the level above as underlay (A3-1).
    pub(super) fn show_foundation_plan(&mut self) {
        self.plan.footing_placed = false;
        if let Some(v) = crate::memberstool::foundation_plan(self.doc.model()) {
            self.active_view = Some(v);
            self.status = "Foundation plan: the footings, under the floor above.".into();
            return;
        }
        let lowest = creabim_core::levels::sorted(self.doc.model())
            .first()
            .map_or(0.0, |(_, _, l)| l.elevation);
        let level = Element::new(
            "Foundation",
            ElementKind::Level(creabim_core::Level {
                elevation: lowest - 0.6,
                height: 0.6,
            }),
        );
        let mut view = creabim_core::View::plan(level.id);
        view.underlay = creabim_core::Underlay::Above;
        let view = Element::new("Foundation plan", ElementKind::View(view));
        let plan = view.id;
        let tx = creabim_core::Transaction::new("Make a Foundation plan")
            .insert(level)
            .insert(view);
        match self.doc.commit(tx) {
            Ok(()) => {
                self.active_view = Some(plan);
                self.status = format!(
                    "Made a Foundation plan at {}, with the floor above as underlay.",
                    crate::units::elevation(lowest - 0.6)
                );
            }
            Err(e) => self.status = format!("Couldn't make a Foundation plan: {e}"),
        }
    }

    /// Run an action picked in a menu, a toolbar or the project browser.
    pub(super) fn run_action(&mut self, ctx: &egui::Context, id: &str) {
        let (head, arg) = id.split_once(':').unwrap_or((id, ""));
        let index = arg.parse::<usize>().ok();
        let by_uuid = |s: &Self| {
            s.doc
                .model()
                .iter()
                .find(|e| e.id.0.to_string() == arg)
                .map(|e| e.id)
        };
        if self.area_action(head, arg) {
            return;
        }
        match head {
            "window" => {
                if let Some(i) = index {
                    self.switch_project(i);
                }
            }
            "window.next" => self.next_project(),
            "addselected" => self.add_selected(ctx),
            "window.close" => {
                if self.unsaved() && arg != "discard" {
                    self.status = format!(
                        "{} has unsaved changes: save it (Ctrl+S), or Window › Close without saving.",
                        crate::app::openprojects::project_name(&self.path)
                    );
                } else if !self.close_project() {
                    self.status = "It is the only open project: open or make another first, or quit.".into();
                }
            }
            "cmd" => {
                if let Some(c) = Command::ALL.into_iter().find(|c| format!("{c:?}") == arg) {
                    self.run_command(ctx, c, None);
                }
            }
            "ctx" => {
                let Some(c) = Command::ALL.into_iter().find(|c| format!("{c:?}") == arg) else {
                    return;
                };
                let at = if self.shell.context_3d {
                    self.menu_at_3d
                } else {
                    self.plan.menu_at
                };
                match (c, c.modal()) {
                    (_, Some(m)) => self.arm(c, m),
                    (Command::WorkplaneHere, None) if self.shell.context_3d => match self
                        .menu_plane_3d
                    {
                        Some(plane) => self.set_workplane(plane, "on a face".into()),
                        None => {
                            self.status = "Right-click a face to put the workplane on it.".into()
                        }
                    },
                    _ => self.run_command(ctx, c, at),
                }
            }
            "tab" => {
                if let Some(i) = index.filter(|i| *i < crate::tooltabs::TABS.len()) {
                    self.shell.settings.tools_tab = i;
                    self.shell.settings.store();
                }
            }
            "tool" => {
                if let Some(why) = index
                    .and_then(|i| Tool::ALL.get(i))
                    .and_then(|t| self.tool_unusable(*t).map(|w| (t.label(), w)))
                {
                    self.status = format!("{}: not here, {}.", why.0, why.1);
                    return;
                }
                if let Some(t) = index.and_then(|i| Tool::ALL.get(i)) {
                    // a detail path being drawn is kept, not dropped
                    crate::detailtool::keep(&mut self.doc, &mut self.plan, &mut self.selection);
                    self.plan.tool = *t;
                    self.plan.cancel();
                    // a chain begun in 3D ends with its tool (MU40)
                    self.pending_3d = None;
                    self.beam_face = None;
                    self.plan.members.last_beam = None;
                    self.status = t.hint().into();
                    if *t == Tool::Guide && self.shell.settings.guides_hidden {
                        // drawing guides you can't see helps no one
                        self.set_guides_hidden(false);
                        self.status = format!("Guides shown again. {}", t.hint());
                    }
                    if *t == Tool::Level && !self.shows_section() {
                        // level lines need a section or elevation; anywhere
                        // else the levels are edited in their window
                        self.open_levels();
                        self.status = "Levels window: add, rename and move levels here. To draw a level line, open a section or elevation.".into();
                    }
                }
            }
            "view" => {
                if let Some(v) = by_uuid(self) {
                    self.active_view = Some(v);
                }
            }
            "place" => {
                if let (Some(view), Some(sheet)) = (
                    by_uuid(self),
                    self.active_view.filter(|id| self.is_sheet(*id)),
                ) {
                    self.place_view(sheet, view);
                }
            }
            "find" => {
                if let Some(id) = by_uuid(self) {
                    self.selection.only(id);
                    self.frame_selection();
                    self.status = format!(
                        "{} selected and framed.",
                        crate::hoverpick::describe(self.doc.model(), id)
                    );
                }
            }
            // a link to a website, from the guide: the system's browser
            "url" if arg.starts_with("https://") || arg.starts_with("http://") => {
                ctx.open_url(egui::OpenUrl::new_tab(arg));
                self.status = format!("Opened {arg} in your browser.");
            }
            "vpscale" => {
                // the scale of the view placed in the selected viewport
                let view =
                    self.selection
                        .active
                        .and_then(|id| match &self.doc.model().get(id)?.kind {
                            ElementKind::Viewport(vp) => Some(vp.view),
                            _ => None,
                        });
                if let (Some(view), Ok(scale)) = (view, arg.parse::<f64>()) {
                    self.set_view_scale(view, scale);
                }
            }
            "pivot" => {
                if let Some(p) = index.and_then(|i| crate::modal::Pivot::ALL.get(i)) {
                    self.plan.pivot = *p;
                }
            }
            "cursor.clear" => self.plan.cursor = None,
            "wp.level" => {
                self.workplane = None;
                self.geometry_key = None;
                self.status = "Workplane: the working level.".into();
            }
            "wp.face" => {
                self.plane_pick = Some(PlanePick::Face);
                self.status = "Click a face in the 3D view to put the workplane on it.".into();
            }
            "wp.points" => {
                self.plane_pick = Some(PlanePick::Points(vec![]));
                self.status = "Click three points in the 3D view for the workplane.".into();
            }
            "wp.offset" => {
                if let Some((_, z)) = self.work_level() {
                    self.set_workplane(
                        Workplane::ground(z),
                        format!("level at {}", crate::units::elevation(z)),
                    );
                }
            }
            "snap.on" => {
                self.plan.snap.on = !self.plan.snap.on;
                self.status = format!(
                    "<Osnap {}> F3 turns object snaps {}.",
                    if self.plan.snap.on { "on" } else { "off" },
                    if self.plan.snap.on { "off" } else { "on" },
                );
            }
            // AutoCAD's Ortho and Polar turn each other off
            "snap.ortho" => {
                let s = &mut self.plan.snap;
                s.ortho = !s.ortho;
                if s.ortho {
                    s.axis = false;
                }
                self.status = format!("<Ortho {}> (F8)", if s.ortho { "on" } else { "off" });
            }
            "snap.polar" => {
                let s = &mut self.plan.snap;
                s.axis = !s.axis;
                if s.axis {
                    s.ortho = false;
                }
                self.status = format!(
                    "<Polar {}> (F10): every {}° from the last point.",
                    if s.axis { "on" } else { "off" },
                    self.plan.guide_step
                );
            }
            "snap.otrack" => {
                let s = &mut self.plan.snap;
                s.references = !s.references;
                self.status = format!(
                    "<Object snap tracking {}> (F11): rest on a snap point to track from it.",
                    if s.references { "on" } else { "off" }
                );
            }
            "snap.grid" => {
                let s = &mut self.plan.snap;
                s.increment = !s.increment;
                self.status = format!(
                    "<Snap {}> (F9){}",
                    if s.increment { "on" } else { "off" },
                    if s.increment {
                        format!(": points land every {}.", s.step_label())
                    } else {
                        String::new()
                    }
                );
            }
            "polar.angle" => {
                if let Ok(a) = arg.parse::<f64>() {
                    self.plan.guide_step = a;
                    self.plan.snap.axis = true;
                    self.plan.snap.ortho = false;
                    self.status = format!("Polar tracking every {a}° (F10).");
                }
            }
            "snapx" => {
                if let Some((_, v)) = index.and_then(|i| self.plan.snap.extras().into_iter().nth(i)) {
                    *v = !*v;
                }
            }
            "osnap.settings" => self.shell.drafting_settings = true,
            // a command from the Disegna menu, as if typed
            "cmdline" => {
                if arg == "toggle" {
                    let s = &mut self.shell.settings;
                    s.command_line = !s.command_line;
                    s.store();
                    self.status = if self.shell.settings.command_line {
                        "Command line on: type a command, such as L, C or TR, in a drawing.".into()
                    } else {
                        "Command line off: single keys are shortcuts again.".into()
                    };
                } else {
                    if arg == "UCSICON toggle" {
                        self.plan.ucs_icon = !self.plan.ucs_icon;
                        return;
                    }
                    // "CIRCLE 3P": the command, then its option
                    let (c, option) = arg.split_once(' ').unwrap_or((arg, ""));
                    self.cmd_start(ctx, c);
                    if !option.is_empty() {
                        self.cmd_enter(ctx, option);
                    }
                }
            }
            "layers.manager" => self.shell.layer_manager = !self.shell.layer_manager,
            "layer.fromsel" | "layer.tocurrent" | "layer.off" | "layer.lock" | "layer.allon" => {
                self.layer_quick(head);
            }
            "osnap.once" => {
                let kinds = crate::snaps::SnapSettings::SWITCH_KINDS;
                let kind = match arg {
                    "none" => Some(crate::snaps::SnapKind::Grid),
                    _ => index.and_then(|i| kinds.get(i).copied()),
                };
                if let Some(k) = kind {
                    self.plan.snap_once = Some(k);
                    self.status = if k == crate::snaps::SnapKind::Grid {
                        "No object snap for the next point.".into()
                    } else {
                        format!("Only {} for the next point.", k.label().to_lowercase())
                    };
                }
            }
            "step.off" => {
                self.plan.snap.increment = false;
                self.status =
                    "Grid snap off: points and drags go exactly where the pointer is.".into();
            }
            "marks.toggle" => {
                let s = &mut self.plan.snap;
                s.marks = !s.marks;
                self.status = if s.marks {
                    format!(
                        "Distance marks every {} while dragging: near one, the drag holds on it.",
                        s.spacing_label()
                    )
                } else {
                    "Distance marks off.".into()
                };
                self.shell.settings.distance_marks = s.marks;
                self.shell.settings.store();
            }
            "step.custom" => {
                self.plan.step_prompt =
                    Some(crate::units::len(self.plan.snap.step_um as f64 / 1e6));
            }
            "step" => {
                if let Some(um) = index.and_then(|i| u32::try_from(i).ok()) {
                    self.plan.snap.increment = true;
                    self.plan.snap.step_um = um;
                    self.status = format!(
                        "Grid snap {}: points land on its grid. Alt+S turns it off; Alt frees one move.",
                        self.plan.snap.step_label()
                    );
                    self.shell.settings.snap_spacing_um = um;
                    self.shell.settings.store();
                }
            }
            "snap.div" => {
                let n = index.unwrap_or(0).min(20) as u8;
                crate::snaps::set_divisions(n);
                self.plan.forget_snaps();
                self.snaps_3d = None;
                self.status = if n == 0 {
                    "Divisions off.".into()
                } else {
                    format!("Divisions: every edge snaps at its {n} even parts while you place or draw anything.")
                };
            }
            "snap.all" | "snap.none" => {
                let on = head == "snap.all";
                self.plan
                    .snap
                    .switches()
                    .into_iter()
                    .for_each(|(_, v)| *v = on);
            }
            "snap" => {
                if let Some((_, v)) =
                    index.and_then(|i| self.plan.snap.switches().into_iter().nth(i))
                {
                    *v = !*v;
                }
            }
            "new.layered" => {
                self.load_model(creabim_core::sample::layered_house());
                self.path = new_path("Layered walls");
                self.status = "Loaded the layered sample house.".into();
            }
            "new.typed" => {
                self.load_model(creabim_core::sample::typed_house());
                self.path = new_path("Wall types");
                self.status =
                    "Loaded the typed sample house: see Materials › Types… for its types.".into();
            }
            "new.furnished" => {
                self.load_model(creabim_core::sample::furnished_house());
                self.path = new_path("Furnished house");
                self.status =
                    "Loaded the furnished sample house: see Create › Catalogue… to place more."
                        .into();
            }
            "new.garden" => {
                self.load_model(creabim_core::garden::garden_house());
                self.path = new_path("House in its garden");
                self.status =
                    "Loaded the garden sample: see Create › Site and Create › Building elements."
                        .into();
            }
            "new.sample" => {
                self.load_model(creabim_core::starter::starter_house());
                self.path = new_path("Starter house");
                self.status = STARTER_LOADED.into();
            }
            "new.simple" => {
                self.load_model(sample_house());
                self.path = new_path("Simple house");
                self.status = "Loaded the simple sample house.".into();
            }
            "new.buried" => {
                self.load_model(creabim_core::sample::sample_with_buried_beam().0);
                self.path = new_path("Beam in a wall");
                self.status = "Loaded the sample house with a beam inside its south wall. Hover it in Section A and press Tab to reach the beam.".into();
            }
            "new.empty" => {
                // two levels, in the units in use
                let units = self.doc.model().units();
                let mut m = Document::new();
                let mut tx = Transaction::new("New project");
                for (name, z) in [("Level 0", 0.0), ("Level 1", 3.0)] {
                    tx = tx.insert(Element::new(
                        name,
                        ElementKind::Level(creabim_core::Level {
                            elevation: z,
                            height: 3.0,
                        }),
                    ));
                }
                let _ = m.commit(tx);
                let tx = creabim_core::units::set_units(m.model(), units);
                let _ = m.commit(tx);
                self.load_model(m.model().clone());
                self.path = new_path("Untitled");
                self.status =
                    "New project with two levels. Pick the Wall tool to start drawing.".into();
            }
            "new.project" => self.open_new_project(ctx),
            "new.sheet" => self.new_sheet(),
            "levels" => self.open_levels(),
            "project.info" => self.project_open = true,
            "level.add" => self.add_level_above(),
            "browser.sort" => {
                if let Some(g) = crate::browser::ViewGroup::from_key(arg) {
                    let tx = crate::browser::sort_auto(self.doc.model(), g);
                    let r = self.doc.commit(tx);
                    self.report(
                        r,
                        match g {
                            crate::browser::ViewGroup::Plans => {
                                "Floor plans sorted by level again; new plans take their place by level.".to_string()
                            }
                            g => format!("{} back in their automatic order.", g.title()),
                        },
                    );
                }
            }
            "units" => self.levels.units_open = true,
            "marks" => self.marks.open = true,
            "graphicstyles" => self.gstyles.open = true,
            "hatches" => self.gstyles.open_patterns(),
            "underlay" => {
                if let Some((view, level)) = self.active_plan() {
                    let u = match arg {
                        "below" => Underlay::Below,
                        "above" => Underlay::Above,
                        "none" => Underlay::None,
                        _ => match by_uuid(self) {
                            Some(l) if l != level => Underlay::Level(l),
                            _ => return,
                        },
                    };
                    self.set_underlay(view, u);
                }
            }
            "new.schedule" => {
                if let Some(c) = index.and_then(|i| ScheduleCategory::ALL.get(i)) {
                    self.new_schedule(*c);
                }
            }
            "open" => self.open_dialog(),
            "import.dxf" => self.import_dxf_dialog(),
            "open.path" => {
                let path = self.path.clone();
                self.open_path(&path);
            }
            "recent" => {
                if let Some(f) = index.and_then(|i| self.recent.files.get(i)).cloned() {
                    self.open_path(&f);
                }
            }
            "recent.clear" => self.recent.clear(),
            "save" => self.save(),
            "saveas" => self.save_as(),
            "link" => {
                if let Some(path) = crate::files::pick_open() {
                    self.link_file(&path);
                }
            }
            "live" => self.live_reload = !self.live_reload,
            "import.report" => {
                if let Some(r) = &mut self.import_report {
                    r.open = true;
                }
            }
            "reload" => {
                let linked = crate::files::linked_files(self.doc.model());
                if let Some(f) = index.and_then(|i| linked.get(i)) {
                    self.reload(f);
                }
            }
            "export.glb" | "export.fcstd" | "export.ifcx" | "export.ifc4" | "export.pdf"
            | "export.svg" | "export.dxf" | "export.xlsx" => self.export(head),
            "export.folder" => self.open_export_folder(),
            "footing.foundation" => self.show_foundation_plan(),
            "placement" => {
                self.placement = match index {
                    Some(1) => PlanPlacement::Window,
                    Some(2) => PlanPlacement::Overlay,
                    Some(3) => PlanPlacement::Hidden,
                    _ => PlanPlacement::Docked,
                }
            }
            "ground.grid" => {
                let s = &mut self.shell.settings;
                s.ground_grid = !s.ground_grid;
                s.store();
                self.geometry_key = None;
                self.status = if self.shell.settings.ground_grid {
                    "Ground grid shown. View > 3D view sets its spacing.".into()
                } else {
                    "Ground grid hidden.".into()
                };
            }
            "xray" => self.set_xray(!self.shell.settings.xray),
            "shadows3d" => {
                // a saved 3D view in the focused area draws on its own: its
                // look's shadows are what the command turns
                if let Some(before) = self.focused_3d_view().cloned() {
                    let mut after = before.clone();
                    let mut on = false;
                    if let ElementKind::View(v) = &mut after.kind {
                        v.look.cues.shadows = match v.look.cues.shadows {
                            Some(_) => None,
                            None => Some(creabim_core::styles::Shadows {
                                direction: -50.0,
                                length: 0.6,
                                opacity: 0.35,
                            }),
                        };
                        on = v.look.cues.shadows.is_some();
                        if on && v.style != creabim_core::ViewStyle::Shaded {
                            v.style = creabim_core::ViewStyle::Shaded;
                        }
                    }
                    let name = before.name.clone();
                    match self
                        .doc
                        .commit(Transaction::new("Sun shadows").replace(before, after))
                    {
                        Ok(_) => {
                            self.status = if on {
                                format!("Sun shadows on in {name}, shaded. Its Properties set where they fall.")
                            } else {
                                format!("Sun shadows off in {name}.")
                            }
                        }
                        Err(e) => self.status = format!("Couldn't change the shadows: {e}"),
                    }
                    return;
                }
                let s = &mut self.shell.settings;
                s.shadows_3d = !s.shadows_3d;
                s.store();
                let lit = self.viewport.as_ref().is_none_or(|v| v.lit());
                self.status = if !lit {
                    "This graphics card can't draw the 3D view's shadows (Help > activity log says why). Saved 3D views and sheets still take them: their Properties, Shadows.".into()
                } else if s.shadows_3d {
                    "Sun shadows on. Render > Sun position moves the sun.".into()
                } else {
                    "Sun shadows off.".into()
                };
            }
            "joints3d" => {
                let s = &mut self.shell.settings;
                s.joints_3d = !s.joints_3d;
                s.store();
                self.geometry_key = None;
                self.status = if s.joints_3d {
                    "Joints between like faces drawn.".into()
                } else {
                    "Joints between like faces left out: a wall on a wall of one material reads as one.".into()
                };
            }
            "occlusion3d" => {
                let s = &mut self.shell.settings;
                s.occlusion_3d = !s.occlusion_3d;
                s.store();
                self.status = if s.occlusion_3d {
                    "Ambient occlusion on: corners and the ground under overhangs shaded.".into()
                } else {
                    "Ambient occlusion off.".into()
                };
            }
            "sun" => {
                let at = match arg {
                    "morning" => Some((100.0, 25.0)),
                    "noon" => Some((180.0, 60.0)),
                    "afternoon" => Some((225.0, 40.0)),
                    "evening" => Some((265.0, 18.0)),
                    _ => None,
                };
                match at {
                    Some((az, alt)) => {
                        let s = &mut self.shell.settings;
                        (s.sun_azimuth, s.sun_altitude) = (az, alt);
                        s.sun_follows_view = false;
                        if !s.shadows_3d && !s.render_3d.is_model() {
                            s.shadows_3d = true;
                        }
                        s.store();
                        self.status = format!("The sun {az:.0}° from true north, {alt:.0}° high.");
                    }
                    None if arg == "follow" => {
                        let s = &mut self.shell.settings;
                        s.sun_follows_view = !s.sun_follows_view;
                        s.store();
                        self.status = if s.sun_follows_view {
                            "The sun turns with the view: the shadow always falls to the left and away.".into()
                        } else {
                            "The real sun, from the project's true north.".into()
                        };
                    }
                    None => self.sun_dialog = true,
                }
            }
            "export3d" => {
                self.export_3d = Some(index.unwrap_or(4000) as u32);
                self.status = "Making the image…".into();
            }
            "render3d" => {
                if let Some(m) = index.and_then(|i| RenderMode::ALL.get(i)) {
                    let s = &mut self.shell.settings;
                    s.render_3d = *m;
                    s.store();
                    self.geometry_key = None;
                    self.status = format!("3D view: {}. {}.", m.label(), m.hint());
                }
            }
            "viewstyle" => {
                if let Some(st) = index.and_then(|i| ViewStyle::ALL.get(i)) {
                    self.set_view_style(*st);
                }
            }
            "guides.toggle" => self.set_guides_hidden(!self.shell.settings.guides_hidden),
            "ground.custom" => {
                let now = ground_spacing(self.shell.settings.ground_grid_spacing);
                self.shell.ground_custom = Some(crate::units::len(now));
            }
            "ground.spacing" => {
                if let Some(v) = index.and_then(|i| GROUND_SPACINGS.get(i)) {
                    let s = &mut self.shell.settings;
                    s.ground_grid_spacing = *v;
                    s.ground_grid = true;
                    s.store();
                    self.geometry_key = None;
                    self.status = format!("Ground grid every {v} m.");
                }
            }
            "plan3d" => self.plan_in_3d = !self.plan_in_3d,
            "divide" => self.open_divide(),
            "split" => self.start_split(),
            "frame" => self.frame_pane(false),
            "nav.fitsel" => self.frame_selection(),
            "sched.csv" => self.schedule_export = Some("csv".into()),
            "sched.xlsx" => self.schedule_export = Some("xlsx".into()),
            "railpick" => {
                if let Some(e) = self.doc.model().iter().find(|e| e.id.0.to_string() == arg) {
                    let (id, opens) = (e.id, matches!(e.kind, ElementKind::View(_) | ElementKind::Sheet(_)));
                    self.selection.only(id);
                    if opens {
                        self.active_view = Some(id);
                    }
                    self.face = None;
                }
            }
            "browser.fold" => {
                self.shell.settings.left_folded = !self.shell.settings.left_folded;
                self.shell.settings.store();
            }
            "props.fold" => {
                self.shell.settings.right_folded = !self.shell.settings.right_folded;
                self.shell.settings.store();
            }
            "mode.object" => {
                if self.plan.edit.is_some() {
                    self.toggle_edit_mode();
                }
            }
            "mode.edit" => {
                if self.plan.edit.is_none() {
                    self.toggle_edit_mode();
                }
            }
            "view.zoomscale" => {
                if let Some(v) = self.active_view {
                    self.plan.zoom_to_scale = Some(v);
                    self.status = "At the drawing's scale: 1 mm on paper is 1 mm on screen.".into();
                }
            }
            "nav.orbitsel" => self.orbit_selection = !self.orbit_selection,
            "nav.ortho" => self.camera.ortho = !self.camera.ortho,
            "nav.verticals" => {
                self.camera.verticals = !self.camera.verticals;
                self.shell.settings.correct_verticals = self.camera.verticals;
                self.shell.settings.store();
                self.status = if self.camera.verticals {
                    "Verticals corrected: vertical edges stay vertical in perspective (two-point perspective).".into()
                } else {
                    "Verticals as the camera sees them (three-point perspective).".into()
                };
            }
            "nav.walk" => self.toggle_walk(),
            "nav.camera" => self.camera_from_3d(),
            "nav.zoomin" => self.camera.zoom(2.0),
            "nav.zoomout" => self.camera.zoom(-2.0),
            "nav.look" => {
                if let Some(l) = index.and_then(|i| crate::camera::Look::ALL.get(i)) {
                    self.camera.look(*l);
                }
            }
            "palette" => self.open_palette(ctx),
            "theme" | "theme.next" => {
                let t = match Theme::from_id(arg) {
                    Some(t) => t,
                    None => self.shell.theme.next(),
                };
                self.set_theme(ctx, t);
            }
            "ui.classic" => {
                self.shell.classic = !self.shell.classic;
                if let Some(web) = &mut self.shell.web {
                    web.hide_all(self.shell.classic);
                }
            }
            "view.shaded" | "view.tag" | "view.tagfixtures" | "view.reveal" | "view.colour"
            | "view.xray" | "view.rooms" | "view.ceiling" | "view.tagrooms" | "view.roomtags"
            // (these four were handled below but never routed here: MU22)
            | "view.tempdims" | "view.ranges" | "view.reference" | "sheet.preview" | "sheet.text"
            // the grid and the axes behind drawings were never routed here
            // either: their menu items did nothing
            | "view.grid" | "view.axes" | "view.north" | "view.walloutline"
            | "sheet.north" | "sheet.scalebar" | "sheet.pdf" | "export.sheets" | "sheet.cloud"
            | "sheet.revtable" | "tag.all" | "sheet.keyplan" | "sheet.guides" => {
                self.view_action(head)
            }
            "cleanup.stacked" => {
                // copies left on their originals (MU24): one undo step
                let ids = creabim_core::checks::stacked_copies(self.doc.model());
                if ids.is_empty() {
                    self.status = "No element sits on a copy of itself.".into();
                } else {
                    let n = ids.len();
                    let tx = creabim_core::Transaction::new("Remove copies on their originals")
                        .remove_all_cascade(self.doc.model(), &ids);
                    let r = self.doc.commit(tx);
                    self.selection.clear();
                    self.report(r, format!("Removed {n} copies that sat exactly on their originals. Ctrl+Z brings them back."));
                }
            }
            "cleanup.overlap" => {
                // walls along each other (MU27): the first time it selects
                // them; asked again with them selected, it merges each pair
                let pairs = creabim_core::checks::overlapping_walls(self.doc.model());
                if pairs.is_empty() {
                    self.status = "No walls overlap along their length.".into();
                    return;
                }
                let all: Vec<ElementId> = pairs.iter().flat_map(|(a, b)| [*a, *b]).collect();
                let picked = all.iter().all(|id| self.selection.contains(*id));
                if !picked {
                    self.selection.extend(all.iter().copied(), false);
                    self.status = format!(
                        "{} pair(s) of walls overlap along their length (selected). Run Overlapping walls again to merge each pair into one wall covering both.",
                        pairs.len()
                    );
                    return;
                }
                let model = self.doc.model();
                let mut tx = creabim_core::Transaction::new("Merge overlapping walls");
                let mut gone: Vec<ElementId> = vec![];
                for (a, b) in &pairs {
                    if gone.contains(a) || gone.contains(b) {
                        continue;
                    }
                    let (Some(ea), Some(eb)) = (model.get(*a), model.get(*b)) else { continue };
                    let (ElementKind::Wall(wa), ElementKind::Wall(wb)) = (&ea.kind, &eb.kind) else { continue };
                    // the thicker one stays, stretched over both
                    let (keep, k, other, o) = if wa.thickness >= wb.thickness { (ea, wa, eb, wb) } else { (eb, wb, ea, wa) };
                    let d = k.direction();
                    let along = |p: glam::DVec2| (p - k.start).dot(d);
                    let lo = [0.0, along(o.start), along(o.end)].into_iter().fold(f64::MAX, f64::min);
                    let hi = [k.length(), along(o.start), along(o.end)].into_iter().fold(f64::MIN, f64::max);
                    let mut after = keep.clone();
                    if let ElementKind::Wall(w) = &mut after.kind {
                        w.start = k.start + d * lo;
                        w.end = k.start + d * hi;
                    }
                    tx = tx.replace(keep.clone(), after);
                    gone.push(other.id);
                }
                let tx = tx.remove_all_cascade(model, &gone);
                let r = self.doc.commit(tx);
                self.selection.clear();
                self.report(r, format!("Merged {} pair(s) of overlapping walls. Ctrl+Z undoes it.", gone.len()));
            }
            "rooms.fromnotes" => {
                self.status = crate::roomtool::rooms_from_notes(&mut self.doc);
            }
            "check.doorways" => {
                let (ids, msg) = crate::roomtool::check_doorways(self.doc.model());
                if !ids.is_empty() {
                    self.selection.extend(ids, false);
                }
                self.status = msg;
            }
            "check.layers" => {
                let (ids, msg) = crate::roomtool::check_layers(self.doc.model());
                if !ids.is_empty() {
                    self.selection.extend(ids, false);
                }
                self.status = msg;
            }
            "hidden.colour3d" => self.set_hidden_colour_3d(!self.shell.settings.hidden_colour_3d),
            "object" => {
                if crate::objecttool::toggle_option(&mut self.plan, arg) {
                    self.catalogue.open = true;
                }
            }
            "part" => crate::partstool::toggle_option(&mut self.plan, arg),
            "member" => {
                if arg == "square" || arg == "round" {
                    self.plan.types.remove(&creabim_core::TypeCategory::Column);
                }
                crate::memberstool::toggle_option(&mut self.plan, arg)
            }
            "slab.mode" => {
                if let Some(m) = index.and_then(|i| crate::slabtool::SlabMode::ALL.get(i)) {
                    crate::slabtool::pick(ctx, Some(*m), None);
                }
            }
            "slab.arc" => crate::slabtool::pick(ctx, None, Some(arg == "1")),
            "sel.shape" => {
                use crate::boxsel::Shape;
                crate::boxsel::set_shape(match arg {
                    "1" => Shape::Circle,
                    "2" => Shape::Lasso,
                    _ => Shape::Box,
                });
            }
            "sel.combine" => {
                use crate::boxsel::Combine;
                crate::boxsel::set_combine(match arg {
                    "1" => Combine::Add,
                    "2" => Combine::Subtract,
                    "3" => Combine::Invert,
                    "4" => Combine::Intersect,
                    _ => Combine::New,
                });
            }
            "sel.pick" => {
                let k: u8 = arg.parse().unwrap_or(0);
                crate::handles::set_pick(if crate::handles::pick() == k { 0 } else { k });
            }
            "sel.invert" => self.select_invert(),
            "sel.linked" => self.select_linked(),
            "sel.random" => self.select_random(),
            "sel.kind" => self.select_kind(arg),
            "sketch.shape" => {
                if let Some(s) = index.and_then(|i| crate::sketch::Shape::ALL.get(i)) {
                    crate::sketch::pick_shape(ctx, *s);
                }
            }
            "note.leader" => self.plan.anno.leader = !self.plan.anno.leader,
            "detail.kind" => {
                if let Some(k) = index.and_then(|i| creabim_core::DetailKind::ALL.get(i)) {
                    // linework keeps the pen it was last drawn in
                    let pen = self.plan.details.kind.as_draft().map(|d| d.1);
                    self.plan.details.pick(*k);
                    if let (Some(pen), creabim_core::DetailKind::Draft { pen: p, .. }) =
                        (pen, &mut self.plan.details.kind)
                    {
                        *p = pen;
                    }
                    self.plan.details.path.clear();
                }
            }
            "detail.symbol" => {
                let def = index
                    .and_then(|i| creabim_core::detail::symbols(self.doc.model()).get(i).map(|s| s.0));
                if let Some(def) = def {
                    self.plan.details.pick(creabim_core::DetailKind::Symbol { def });
                    self.plan.details.path.clear();
                }
            }
            "detail.makesymbol" => self.make_symbol(),
            "detail.layer" => {
                let table = creabim_core::detail::layers(self.doc.model());
                self.plan.details.layer = index
                    .and_then(|i| i.checked_sub(1))
                    .and_then(|i| table.layers.get(i))
                    .map(|l| l.name.clone());
            }
            "detail.linetype" => {
                self.plan.details.linetype = index
                    .and_then(|i| i.checked_sub(1))
                    .and_then(|i| creabim_core::LineType::ALL.get(i))
                    .copied();
            }
            "detail.edit" => {
                if let Some(e) = index.and_then(|i| crate::detailtool::DraftEdit::ALL.get(i)) {
                    self.plan.details.pick_edit(*e);
                    self.plan.status = Some(e.hint().into());
                }
            }
            "detail.pen" => {
                if let (Some(pen), creabim_core::DetailKind::Draft { pen: p, .. }) = (
                    index.and_then(|i| creabim_core::LinePen::ALL.get(i)),
                    &mut self.plan.details.kind,
                ) {
                    *p = *pen;
                }
            }
            "callout.scale" => {
                if let Some(s) = index.and_then(|i| crate::detailtool::CALLOUT_SCALES.get(i)) {
                    self.plan.details.callout_scale = *s;
                }
            }
            _ if self.join_action(head, arg) => {}
            _ if self.crop_action(head, arg) => {}
            _ if self.profiles_action(head, arg) => {}
            _ if self.masters_action(head, arg) => {}
            _ if self.log_action(ctx, head) => {}
            _ if self.similar_action(head, arg) => {}
            _ if self.app_action(ctx, head, arg) => {}
            _ if self.help_action(head, arg) => {}
            _ if self.wall_action(head, arg) => {}
            _ if self.level_action(head, arg) => {}
            _ => {
                if !self.materials_action(head, arg) && !self.drafting_action(head, arg) {
                    self.grid_vis_action(head, arg);
                }
            }
        }
    }

    /// Why `t` can't be used in the view in front, if it can't: the
    /// annotation tools on a sheet, in 3D or a schedule (MU24).
    pub(super) fn tool_unusable(&self, t: Tool) -> Option<&'static str> {
        let front = self
            .active_view
            .and_then(|v| match self.doc.model().get(v).map(|e| &e.kind) {
                Some(ElementKind::Sheet(_)) => Some("sheet"),
                Some(ElementKind::View(view)) => Some(match view.kind {
                    ViewKind::Plan { .. } | ViewKind::Section { .. } => "drawing",
                    ViewKind::Axonometric { .. } | ViewKind::Perspective { .. } => "3d",
                    ViewKind::Schedule { .. } => "schedule",
                }),
                _ => None,
            });
        let measures = matches!(
            t,
            Tool::Dimension
                | Tool::Angle
                | Tool::Radius
                | Tool::Diameter
                | Tool::ArcLength
                | Tool::SpotLevel
                | Tool::Tag
                | Tool::Detail
        );
        match front? {
            "sheet" if measures => {
                Some("on a sheet, double-click a view to dimension or tag inside it")
            }
            "3d" if measures || t == Tool::Note => {
                Some("annotation goes in plans, sections and sheets, not the 3D view")
            }
            "schedule" if measures || t == Tool::Note => Some("a schedule takes no annotation"),
            _ => None,
        }
    }

    /// A key plan on `sheet` (Annotate step 5): the lowest floor plan
    /// again as a view of its own at 1:500, its annotation hidden, placed
    /// over the title block, all one undo step.
    pub(super) fn add_key_plan(&mut self, sheet: ElementId) {
        use creabim_core::visibility::Category;
        let model = self.doc.model();
        let plan = model
            .iter()
            .filter_map(|e| match &e.kind {
                ElementKind::View(v)
                    if matches!(v.kind, creabim_core::ViewKind::Plan { .. })
                        && v.callout.is_none() =>
                {
                    let lvl = match v.kind {
                        creabim_core::ViewKind::Plan { level, .. } => {
                            creabim_core::members::elevation(model, level)
                        }
                        _ => 0.0,
                    };
                    Some((lvl, e.clone(), v.clone()))
                }
                _ => None,
            })
            .filter(|(z, ..)| *z >= -0.5)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, from, mut v)) = plan else {
            self.status = "A key plan needs a floor plan to draw from.".into();
            return;
        };
        v.scale = 500.0;
        v.browser_order = None;
        for c in [
            Category::Dimensions,
            Category::Tags,
            Category::Notes,
            Category::Grids,
            Category::SectionMarks,
            Category::Objects,
            Category::Guides,
            Category::Sketches,
        ] {
            if !v.hidden.categories.contains(&c) {
                v.hidden.categories.push(c);
            }
        }
        let view = Element::new(format!("Key plan ({})", from.name), ElementKind::View(v));
        let view_id = view.id;
        let Some(s) = creabim_geom::sheet::sheet_of(model, sheet) else {
            return;
        };
        let m = creabim_geom::sheet::MARGIN;
        let top =
            creabim_geom::sheet::title_block_box(model, sheet).map_or(m + 45.0, |(_, hi)| hi.y);
        let at = glam::DVec2::new(s.width - m - 40.0, top + 30.0);
        // the view first, then its viewport, made against the model with
        // the view in it; one undo step
        if let Err(e) = self
            .doc
            .commit(Transaction::new("Add key plan").insert(view))
        {
            self.status = format!("Couldn't do that: {e}");
            return;
        }
        let vp = creabim_geom::sheet::new_viewport(self.doc.model(), sheet, view_id, at);
        let e = Element::new("Key plan", ElementKind::Viewport(vp));
        let id = e.id;
        let r = self
            .doc
            .commit_merged(Transaction::new("Add key plan").insert(e));
        self.selection.only(id);
        self.report(r, "Key plan placed over the title block: the whole floor at 1:500. Drag it where it goes; it is a view of its own in the browser.");
    }

    pub(super) fn place_view(&mut self, sheet: ElementId, view: ElementId) {
        let at = sheets::free_spot(self.doc.model(), sheet, view);
        let vp = sheets::new_viewport(self.doc.model(), sheet, view, at);
        let e = Element::new("Viewport", ElementKind::Viewport(vp));
        let id = e.id;
        let r = self
            .doc
            .commit(Transaction::new("Place view on sheet").insert(e));
        self.selection.only(id);
        self.report(
            r,
            "Placed the view. Drag it to where it belongs on the sheet.",
        );
    }

    pub(super) fn export(&mut self, what: &str) {
        self.export_inner(what);
        // what was exported can be found from the status bar
        if self.status.starts_with("Exported ") {
            self.last_export = Some(self.status.clone());
        }
    }

    /// Where to write an export: asked with the system's save window, which
    /// starts next to the project with `default`'s name.
    pub(super) fn export_to(&mut self, default: String) -> Option<String> {
        let out = if cfg!(test) {
            Some(default)
        } else {
            Self::ask_export(default)
        }?;
        self.last_export_dir = std::path::absolute(&out)
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()));
        Some(out)
    }

    fn ask_export(default: String) -> Option<String> {
        let ext = std::path::Path::new(&default)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_string();
        let full = std::path::absolute(&default)
            .map(|p| p.display().to_string())
            .unwrap_or(default);
        let asked = std::time::Instant::now();
        let picked = crate::files::pick_save(&full, "Export", &ext);
        // a save window that closes at once never opened (no file picker
        // on this system): write next to the project as before
        if picked.is_none() && asked.elapsed() < std::time::Duration::from_millis(300) {
            return Some(full);
        }
        picked
    }

    /// Open the folder the last export went to, in the system's file browser.
    pub(super) fn open_export_folder(&mut self) {
        let Some(dir) = self.last_export_dir.clone() else {
            return;
        };
        let r = crate::files::open_folder(&dir);
        self.report(r, format!("Opened {}.", dir.display()));
    }

    fn export_inner(&mut self, what: &str) {
        match what {
            "export.glb" => {
                let Some(out) = self.export_to(with_extension(&self.path, "glb")) else {
                    return;
                };
                let r = std::fs::write(&out, creabim_exchange::gltf::export_glb(self.doc.model()));
                self.report(r, format!("Exported {out}. In Blender: File > Import > glTF, or use the Volumen add-on."));
            }
            "export.fcstd" => {
                let Some(out) = self.export_to(with_extension(&self.path, "FCStd")) else {
                    return;
                };
                let r =
                    creabim_exchange::freecad::export_fcstd(self.doc.model(), &stem(&self.path))
                        .map_err(|e| e.to_string())
                        .and_then(|b| std::fs::write(&out, b).map_err(|e| e.to_string()));
                self.report(r, format!("Exported {out}"));
            }
            "export.ifcx" => {
                let Some(out) = self.export_to(with_extension(&self.path, "ifcx")) else {
                    return;
                };
                let r = std::fs::write(&out, creabim_ifc::export_ifcx(self.doc.model()));
                self.report(r, format!("Exported {out}"));
            }
            // first how walls and slabs go out (MU20), then where
            "export.ifc4" => self.ifc_dialog = true,
            "export.xlsx" => {
                let Some(out) = self.export_to(with_extension(&self.path, "xlsx")) else {
                    return;
                };
                let model = self.doc.model();
                let n = creabim_geom::xlsx::schedules(model).len();
                let r = creabim_geom::xlsx::schedules_xlsx(model, &stem(&self.path))
                    .and_then(|b| std::fs::write(&out, b).map_err(|e| e.to_string()));
                self.report(r, format!("Exported {n} schedules and a summary to {out}"));
            }
            "export.pdf" if !cfg!(test) => {
                self.sheets_export_open = true;
            }
            "export.pdf" => {
                let Some(out) = self.export_to(with_extension(&self.path, "pdf")) else {
                    return;
                };
                if sheets::sheets(self.doc.model()).is_empty() {
                    self.status = "There are no sheets to export yet.".into();
                } else {
                    let pdf = sheets::sheets_pdf(self.doc.model(), &self.sheet_info());
                    let r = std::fs::write(&out, pdf);
                    let n = sheets::sheets(self.doc.model()).len();
                    self.report(r, format!("Exported {n} sheets to {out}"));
                }
            }
            "export.svg" => {
                if let Some(sheet) = self.active_view.filter(|id| self.is_sheet(*id)) {
                    let number = sheets::sheet_of(self.doc.model(), sheet)
                        .map(|s| s.number.clone())
                        .unwrap_or_default();
                    let Some(out) =
                        self.export_to(with_extension(&self.path, &format!("{number}.svg")))
                    else {
                        return;
                    };
                    if let Some(svg) =
                        sheets::sheet_svg(self.doc.model(), sheet, &self.sheet_info())
                    {
                        let r = std::fs::write(&out, svg);
                        self.report(r, format!("Exported {out}"));
                    }
                } else if let Some(view) = self.active_view {
                    let name = self
                        .doc
                        .model()
                        .get(view)
                        .map(|e| e.name.replace(' ', "-"))
                        .unwrap_or_default();
                    let scale = self.view(view).map_or(100.0, |v| v.scale);
                    let Some(out) =
                        self.export_to(with_extension(&self.path, &format!("{name}.svg")))
                    else {
                        return;
                    };
                    if let Some(d) = self.drawing(view) {
                        let r = std::fs::write(&out, d.to_svg(scale));
                        self.report(r, format!("Exported {out} at 1:{scale:.0}"));
                    }
                }
            }
            "export.dxf" => {
                if let Some(sheet) = self.active_view.filter(|id| self.is_sheet(*id)) {
                    let number = sheets::sheet_of(self.doc.model(), sheet)
                        .map(|s| s.number.clone())
                        .unwrap_or_default();
                    let Some(out) =
                        self.export_to(with_extension(&self.path, &format!("{number}.dxf")))
                    else {
                        return;
                    };
                    if let Some(dxf) =
                        sheets::sheet_dxf(self.doc.model(), sheet, &self.sheet_info())
                    {
                        let r = std::fs::write(&out, dxf);
                        self.report(r, format!("Exported {out}"));
                    }
                } else if let Some(view) = self.active_view {
                    let name = self
                        .doc
                        .model()
                        .get(view)
                        .map(|e| e.name.replace(' ', "-"))
                        .unwrap_or_default();
                    let scale = self.view(view).map_or(100.0, |v| v.scale);
                    let Some(out) =
                        self.export_to(with_extension(&self.path, &format!("{name}.dxf")))
                    else {
                        return;
                    };
                    if let Some(d) = self.drawing(view) {
                        let r = std::fs::write(&out, d.to_dxf(scale));
                        self.report(r, format!("Exported {out}, full size in millimetres"));
                    }
                }
            }
            _ => {}
        }
    }

    /// The value the active view's number field shows: cut height, depth or
    /// altitude.
    fn view_number(&self) -> Option<(&'static str, f64, &'static str, ElementId)> {
        let id = self.active_view?;
        let v = self.view(id)?;
        match &v.kind {
            ViewKind::Plan { cut_height, .. } => Some(("Cut height", *cut_height, "m", id)),
            ViewKind::Section { depth, .. } => Some(("Depth", *depth, "m", id)),
            ViewKind::Axonometric { altitude, .. } => Some(("Altitude", *altitude, "°", id)),
            ViewKind::Perspective { fov, .. } => Some(("Angle", *fov, "°", id)),
            ViewKind::Schedule { .. } => None,
        }
    }

    pub(super) fn set_view_number(&mut self, value: f64) {
        let Some(id) = self.active_view else { return };
        let Some(mut v) = self.view(id).cloned() else {
            return;
        };
        match &mut v.kind {
            ViewKind::Plan { cut_height, .. } => *cut_height = value.clamp(0.1, 200.0),
            ViewKind::Section { depth, .. } => *depth = value.clamp(0.1, 200.0),
            ViewKind::Axonometric { altitude, .. } => *altitude = value.clamp(-89.0, 89.0),
            ViewKind::Perspective { fov, .. } => *fov = value.clamp(5.0, 150.0),
            ViewKind::Schedule { .. } => return,
        }
        let r = self
            .doc
            .edit_merged(id, "Change view", |e| e.kind = ElementKind::View(v.clone()));
        self.report(r, "View changed.");
    }

    /// Draw `view` at 1:`scale`. Each sheet it is placed on keeps the
    /// middle of it where it was, so the viewport grows or shrinks round
    /// its centre. One undo step.
    pub(super) fn set_view_scale(&mut self, view: ElementId, scale: f64) {
        let Some(before) = self.doc.model().get(view).cloned() else {
            return;
        };
        let ElementKind::View(v) = &before.kind else {
            return;
        };
        let old = v.scale;
        if (old - scale).abs() < 1e-9 || scale < 1.0 {
            return;
        }
        let mid = self
            .drawing(view)
            .and_then(|d| d.bounds())
            .map(|(lo, hi)| (lo + hi) / 2.0);
        let mut after = before.clone();
        if let ElementKind::View(v) = &mut after.kind {
            v.scale = scale;
        }
        let mut tx = Transaction::new("View scale").replace(before, after);
        for e in self.doc.model().iter() {
            let ElementKind::Viewport(vp) = &e.kind else {
                continue;
            };
            if vp.view != view {
                continue;
            }
            let Some(m) = vp.crop.map(|[lo, hi]| (lo + hi) / 2.0).or(mid) else {
                continue;
            };
            let mut moved = e.clone();
            if let ElementKind::Viewport(p) = &mut moved.kind {
                p.center = sheetview::rescaled_center(vp, m, old, scale).round();
            }
            tx = tx.replace(e.clone(), moved);
        }
        let r = self.doc.commit(tx);
        self.report(
            r,
            format!("Drawn at 1:{scale:.0}, on its sheets too: each viewport grows or shrinks round its centre."),
        );
    }

    /// The scales a placed view can be drawn at, for its right-click menu.
    fn viewport_scale_items(&self, view: ElementId) -> Vec<Item> {
        let now = self.view(view).map_or(0.0, |v| v.scale);
        let mut items: Vec<Item> = sheetview::SCALES
            .iter()
            .map(|s| {
                Item::new(format!("vpscale:{s:.0}"), format!("1:{s:.0}"))
                    .checked((s - now).abs() < 1e-6)
            })
            .collect();
        if !sheetview::SCALES.iter().any(|s| (s - now).abs() < 1e-6) {
            items.push(Item::Separator);
            items.push(
                Item::new(
                    "vpscale.custom",
                    format!("1:{now:.0} (custom, set in Properties)"),
                )
                .checked(true)
                .enabled(false),
            );
        }
        items
    }

    /// How the 3D view can draw, the one it uses ticked.
    fn render_items(&self) -> Vec<Item> {
        RenderMode::ALL
            .iter()
            .enumerate()
            .map(|(i, m)| {
                Item::new(format!("render3d:{i}"), m.label())
                    .checked(self.shell.settings.render_3d == *m)
                    .icon(m.icon())
                    .hint(m.hint())
            })
            .chain(self.light_items())
            .collect()
    }

    /// The saved 3D view the focused area shows in 2D, drawn on its own
    /// (not by the 3D view's renderer).
    fn focused_3d_view(&self) -> Option<&creabim_core::Element> {
        let id = match self.areas.root.areas().get(self.areas.focus)? {
            crate::areas::Shows::View(v) => *v,
            _ => return None,
        };
        self.doc.model().get(id).filter(|e| {
            matches!(&e.kind, ElementKind::View(v) if matches!(
                v.kind,
                ViewKind::Axonometric { .. } | ViewKind::Perspective { .. }
            ))
        })
    }

    /// The sun and sky of the 3D view, and its image at print size.
    fn light_items(&self) -> Vec<Item> {
        let s = &self.shell.settings;
        let shadows_on = match self.focused_3d_view().map(|e| &e.kind) {
            Some(ElementKind::View(v)) => v.look.cues.shadows.is_some(),
            _ => s.shadows_3d,
        };
        let sun = |key: &str, label: &str, az: f64, alt: f64| {
            Item::new(format!("sun:{key}"), label)
                .checked(
                    !s.sun_follows_view
                        && (s.sun_azimuth - az).abs() < 0.5
                        && (s.sun_altitude - alt).abs() < 0.5,
                )
                .hint(format!("The sun {az:.0}° from true north, {alt:.0}° high"))
        };
        vec![
            Item::Separator,
            Item::new("shadows3d", "Sun shadows")
                .checked(shadows_on)
                .icon("sun")
                .hint("The sun casts shadows on the model and the ground, from the project's true north"),
            Item::new("joints3d", "Joints between like faces")
                .checked(s.joints_3d)
                .hint("In the white model and the maquette: draw the line where two faces of one material carry on in one plane, as a wall on the wall below"),
            Item::new("occlusion3d", "Ambient occlusion")
                .checked(s.occlusion_3d)
                .icon("moon")
                .hint("Corners, recesses and the ground under overhangs shaded by the sky"),
            Item::sub(
                "Sun position",
                vec![
                    Item::new("sun:follow", "Turn with the view")
                        .checked(s.sun_follows_view)
                        .hint("The sun keeps to the same side of the view as you orbit, so the shadow always shows"),
                    sun("morning", "Morning (east, low)", 100.0, 25.0),
                    sun("noon", "Midday (south, high)", 180.0, 60.0),
                    sun("afternoon", "Afternoon (south-west)", 225.0, 40.0),
                    sun("evening", "Evening (west, low)", 265.0, 18.0),
                    Item::new("sun:dialog", "Sun and shadows…")
                        .hint("Where the sun stands, and how strong the shadows and the shading of corners are"),
                ],
            )
            .icon("sun"),
            Item::sub(
                "Save image",
                [2000u32, 4000, 8000]
                    .into_iter()
                    .map(|w| {
                        Item::new(format!("export3d:{w}"), format!("{w} pixels wide…"))
                            .hint("The 3D view as it is now, as a PNG image at high resolution")
                    })
                    .collect(),
            )
            .icon("image"),
        ]
    }

    /// How the active section, elevation or 3D view can draw.
    fn view_style_items(&self) -> Vec<Item> {
        let now = self
            .active_view
            .and_then(|id| self.view(id))
            .map(|v| v.style);
        ViewStyle::ALL
            .iter()
            .enumerate()
            .map(|(i, s)| {
                Item::new(format!("viewstyle:{i}"), s.label())
                    .checked(now == Some(*s))
                    .icon(view_style_icon(*s))
            })
            .collect()
    }

    /// Draw the active view in `style`.
    pub(super) fn set_view_style(&mut self, style: ViewStyle) {
        let Some(id) = self.active_view else { return };
        let Some(mut v) = self.view(id).cloned() else {
            return;
        };
        v.style = style;
        let r = self
            .doc
            .edit_merged(id, "View style", |e| e.kind = ElementKind::View(v.clone()));
        self.report(r, format!("Drawn {}.", style.label().to_lowercase()));
    }

    fn view_action(&mut self, what: &str) {
        let Some(id) = self.active_view else { return };
        match what {
            "view.shaded" => {
                let Some(mut v) = self.view(id).cloned() else {
                    return;
                };
                v.style = if v.style == ViewStyle::Shaded {
                    ViewStyle::HiddenLine
                } else {
                    ViewStyle::Shaded
                };
                let r = self
                    .doc
                    .edit_merged(id, "Change view", |e| e.kind = ElementKind::View(v.clone()));
                self.report(r, "View changed.");
            }
            "view.rooms" | "view.ceiling" => {
                let Some(mut v) = self.view(id).cloned() else {
                    return;
                };
                if what == "view.rooms" {
                    v.room_colours = !v.room_colours;
                } else {
                    v.ceiling_plan = !v.ceiling_plan;
                }
                let r = self
                    .doc
                    .edit_merged(id, "Change view", |e| e.kind = ElementKind::View(v.clone()));
                self.report(r, "View changed.");
            }
            "view.roomtags" => {
                let Some(mut v) = self.view(id).cloned() else {
                    return;
                };
                let on = !v.shows_room_tags();
                v.room_tags = Some(on);
                let r = self
                    .doc
                    .edit_merged(id, "Change view", |e| e.kind = ElementKind::View(v.clone()));
                self.report(
                    r,
                    if on {
                        "Room tags shown in this view."
                    } else {
                        "Room tags hidden in this view."
                    },
                );
            }
            "view.tagrooms" => {
                self.status = match crate::roomtool::tag_rooms(&mut self.doc, id) {
                    Ok(0) => "Every room on this plan is tagged already.".into(),
                    Ok(n) => format!("Tagged {n} rooms. Drag a tag to move it; pick what it shows in Properties."),
                    Err(e) => format!("Couldn't do that: {e}"),
                };
            }
            "view.reveal" => self.toggle_hidden_elements(id),
            "view.colour" => self.toggle_hidden_colour(id),
            "view.xray" => self.toggle_view_xray(id),
            "view.reference" => {
                // the Trace tab of the view in the focused area (MU19)
                if matches!(self.vis_target(false), Some(gridvis::VisTarget::View(_))) {
                    self.selection.clear();
                    self.prop_tab = PropTab::Trace;
                    self.status = "Add a reference in Properties > Trace: another view, a picture or a DXF drawing.".into();
                } else {
                    self.status = "Open a plan or a section first: references show in them.".into();
                }
            }
            "sheet.text" => {
                self.plan.tool = Tool::Note;
                self.plan.cancel();
                self.status = "Text on the sheet: click where it starts, then type.".into();
            }
            "sheet.picture" => {
                if let Some(sheet) = self.active_view.filter(|id| self.is_sheet(*id)) {
                    self.add_sheet_picture(sheet);
                }
            }
            "sheet.north" | "sheet.scalebar" => {
                if let Some(sheet) = self.active_view.filter(|id| self.is_sheet(*id)) {
                    self.add_paper_mark(sheet, what == "sheet.north");
                }
            }
            "sheet.pdf" => self.export_sheets_now(true),
            "sheet.guides" => {
                self.plan.sheet_guides = !self.plan.sheet_guides;
                self.status = if self.plan.sheet_guides {
                    "Guides on: drag one out of a ruler at the sheet's top or left edge.".into()
                } else {
                    "Guides hidden; they are kept with the sheet.".into()
                };
            }
            "sheet.keyplan" => {
                if let Some(sheet) = self.active_view.filter(|id| self.is_sheet(*id)) {
                    self.add_key_plan(sheet);
                }
            }
            "sheet.cloud" | "sheet.revtable" => {
                if let Some(sheet) = self.active_view.filter(|id| self.is_sheet(*id)) {
                    self.add_revision_mark(sheet, what == "sheet.revtable");
                }
            }
            "tag.all" => {
                // doors and windows, fixtures and rooms, at once (Annotate board)
                let Some(view) = self.active_view else { return };
                let a = planview::tag_openings(&mut self.doc, view).unwrap_or(0);
                let b = planview::tag_fixtures(&mut self.doc, view).unwrap_or(0);
                let c = crate::roomtool::tag_rooms(&mut self.doc, view).unwrap_or(0);
                self.status = match a + b + c {
                    0 => "Everything here is tagged already (tags go on plans and sections).".into(),
                    _ => format!("Tagged {a} doors and windows, {b} fixtures, {c} rooms. Drag a tag to move it."),
                };
            }
            "export.sheets" => self.sheets_export_open = true,
            "sheet.preview" => {
                self.print_preview = !self.print_preview;
                self.status = if self.print_preview {
                    "Print preview: the sheet as it prints, on white.".into()
                } else {
                    "Back to the working paper.".into()
                };
            }
            "view.ranges" => {
                self.plan.plan_ranges = !self.plan.plan_ranges;
                self.status = if self.plan.plan_ranges {
                    "Plan ranges: each floor plan's cut (solid) and view depth (dashed). Drag a grip at the right to change it.".into()
                } else {
                    "Plan ranges hidden.".into()
                };
            }
            "view.grid" => {
                let s = &mut self.shell.settings;
                s.plan_grid = !s.plan_grid;
                s.store();
                self.status = if self.shell.settings.plan_grid {
                    "Grid on behind drawings.".into()
                } else {
                    "Grid off: plain paper behind drawings.".into()
                };
            }
            "view.axes" => {
                let s = &mut self.shell.settings;
                s.axis_lines = !s.axis_lines;
                s.store();
                self.geometry_key = None;
                self.status = if self.shell.settings.axis_lines {
                    "X and Y axes on: red along X, green along Y, through the origin.".into()
                } else {
                    "X and Y axes off.".into()
                };
            }
            "view.tempdims" => {
                self.plan.temp_dims_off = !self.plan.temp_dims_off;
                self.shell.settings.temp_dims_off = self.plan.temp_dims_off;
                self.shell.settings.store();
                self.status = if self.plan.temp_dims_off {
                    "Temporary dimensions off: none show by what you select. The button turns them back on.".into()
                } else {
                    "Temporary dimensions on.".into()
                };
            }
            "view.walloutline" => {
                let Some(mut v) = self.view(id).cloned() else {
                    return;
                };
                if !matches!(v.kind, ViewKind::Plan { .. } | ViewKind::Section { .. }) {
                    return;
                }
                let on = !v.graphics.walls_outlined(v.scale);
                v.graphics.wall_outline_from = on.then_some(1.0);
                let r = self
                    .doc
                    .edit_merged(id, "Wall layers", |e| e.kind = ElementKind::View(v.clone()));
                self.report(
                    r,
                    if on {
                        "Walls by their outline only: one mass each, no lines between layers. Properties › Graphics › Walls can make it from a scale on."
                    } else {
                        "Walls with every layer."
                    },
                );
            }
            "view.north" => {
                let Some(v) = self.view(id) else { return };
                if !matches!(v.kind, ViewKind::Plan { .. }) {
                    self.status = "A north arrow goes in a plan: open one first.".into();
                    return;
                }
                // where the view is looking, then dragged where it goes
                let at = self
                    .plan
                    .cameras
                    .get(&id)
                    .map_or(glam::DVec2::ZERO, |c| c.0);
                let mut mark = creabim_core::PaperMark::north_arrow(id, at);
                mark.size = 10.0;
                let e = Element::new("North arrow", ElementKind::PaperMark(mark));
                let new = e.id;
                let r = self
                    .doc
                    .commit(creabim_core::Transaction::new("Add north arrow").insert(e));
                if r.is_ok() {
                    self.selection.only(new);
                }
                self.report(
                    r.map(|_| ()),
                    "North arrow added, turned to the project's true north (Project information). Drag it where it goes; Properties sets its size.",
                );
            }
            "view.tag" => {
                let r = planview::tag_openings(&mut self.doc, id);
                self.status = match r {
                    Ok(0) => "Every door and window here is tagged already.".into(),
                    Ok(n) => format!("Tagged {n} doors and windows. Drag a tag to move it."),
                    Err(e) => format!("Couldn't do that: {e}"),
                };
            }
            "view.tagfixtures" => {
                let r = planview::tag_fixtures(&mut self.doc, id);
                self.status = match r {
                    Ok(0) => "Every fixture here is tagged already (tags go on plans).".into(),
                    Ok(n) => {
                        format!("Tagged {n} fixtures with their type marks. Drag a tag to move it.")
                    }
                    Err(e) => format!("Couldn't do that: {e}"),
                };
            }
            _ => {}
        }
    }

    /// The tool options strip: what the tool in use (or the running Move
    /// or Rotate) can be set to. It has its own row under the tools, so it
    /// never covers a view or its buttons.
    /// A number set in the tool bar, or in Properties' "Next …" (MU18).
    pub(super) fn set_tool_number(&mut self, key: &str, v: f64) {
        match key {
            "wall.thickness" => {
                // a size of its own: new walls have no type
                self.plan.types.remove(&creabim_core::TypeCategory::Wall);
                self.plan.wall_thickness = v.clamp(0.05, 1.0)
            }
            k if k.starts_with("object.") => crate::objecttool::set_option(&mut self.plan, k, v),
            k if k.starts_with("part.") => crate::partstool::set_option(&mut self.plan, k, v),
            k if k.starts_with("member.") => {
                if k.contains("column") {
                    self.plan.types.remove(&creabim_core::TypeCategory::Column);
                }
                if k.contains("beam") {
                    self.plan.types.remove(&creabim_core::TypeCategory::Beam);
                }
                if k.contains("door_") {
                    self.plan.types.remove(&creabim_core::TypeCategory::Door);
                }
                if k.contains("window_") {
                    self.plan.types.remove(&creabim_core::TypeCategory::Window);
                }
                crate::memberstool::set_option(&mut self.plan, k, v)
            }
            "view.number" => self.set_view_number(v),
            "detail.width" => self.plan.details.width = v.clamp(0.0, 5.0),
            "camera.height" => self.plan.details.camera_height = v.clamp(0.0, 100.0),
            "camera.fov" => self.plan.details.camera_fov = v.clamp(5.0, 150.0),
            "detail.radius" => self.plan.details.radius = v.clamp(0.0, 100.0),
            "detail.chamfer" => self.plan.details.chamfer = v.clamp(0.0, 100.0),
            "detail.offset" => self.plan.details.offset = v.clamp(0.0, 1000.0),
            "detail.across" => self.plan.details.across = v.round().clamp(1.0, 200.0) as u32,
            "detail.up" => self.plan.details.up = v.round().clamp(1.0, 200.0) as u32,
            "detail.stepx" => self.plan.details.step.x = v.clamp(-1000.0, 1000.0),
            "detail.stepy" => self.plan.details.step.y = v.clamp(-1000.0, 1000.0),
            "detail.count" => self.plan.details.count = v.round().clamp(1.0, 360.0) as u32,
            "detail.angle" => self.plan.details.angle = v.clamp(1.0, 360.0),
            "detail.sides" => {
                if let creabim_core::DetailKind::Draft {
                    shape: creabim_core::DraftShape::Polygon { sides },
                    ..
                } = &mut self.plan.details.kind
                {
                    *sides = v.round().clamp(3.0, 64.0) as u8;
                }
            }
            "dim.spacing" => {
                self.plan.dim_step_size = v.clamp(0.5, 100.0);
                self.plan.dim_step_mm = self.plan.dim_step_size;
            }
            _ => {}
        }
    }

    pub(super) fn tool_strip(&self, ctx: &egui::Context) -> (Value, Vec<Value>) {
        let seg = |items: Vec<Value>| json!({"kind": "seg", "items": items});
        let opt = |id: String, label: &str, on: bool, hint: &str| json!({"id": id, "label": label, "on": on, "hint": hint});
        let mut options = vec![];
        if let Some(m) = &self.plan.modal {
            let verb = m.mode.verb();
            let icon = match m.mode {
                crate::modal::Mode::Move => "move",
                crate::modal::Mode::Rotate => "rotate-cw",
                crate::modal::Mode::Scale => "scaling",
                crate::modal::Mode::Mirror => "flip-horizontal-2",
                crate::modal::Mode::Offset => "offset",
                crate::modal::Mode::Grip => "spline",
            };
            return (json!({"label": verb, "icon": icon}), options);
        }
        if let Some((m, _)) = self.plan.armed {
            let verb = format!("{m:?}");
            let icon = match m {
                crate::modal::Mode::Move => "move",
                crate::modal::Mode::Rotate => "rotate-cw",
                crate::modal::Mode::Scale => "scaling",
                crate::modal::Mode::Mirror => "flip-horizontal-2",
                crate::modal::Mode::Offset => "offset",
                crate::modal::Mode::Grip => "spline",
            };
            return (
                json!({"label": verb, "icon": icon, "hint": self.status}),
                options,
            );
        }
        let tool = self.plan.tool;
        if let Some(name) = self.tool_type_label() {
            options.push(json!({
                "kind": "menu", "key": "type.tool", "label": "Type", "value": name,
                "hint": "The type new elements are drawn as: they share its values, and follow it when it changes",
            }));
        }
        if tool == Tool::Wall {
            // straight, an arc, or a circle (MU40)
            options.push(seg([
                (
                    "wall.shape:0",
                    "Straight",
                    "Click to start, click for each corner",
                ),
                (
                    "wall.shape:1",
                    "Arc",
                    "Its start, its end, then a point it passes through",
                ),
                ("wall.shape:2", "Circle", "Its centre, then a point on it"),
                (
                    "wall.shape:3",
                    "Rectangle",
                    "Two opposite corners: four walls joined at the corners",
                ),
            ]
            .iter()
            .enumerate()
            .map(|(i, (id, label, hint))| {
                opt(
                    id.to_string(),
                    label,
                    self.plan.wall_shape as usize == i,
                    hint,
                )
            })
            .collect()));
            options.push(json!({
                "kind": "number", "key": "wall.thickness", "label": "Thickness",
                "value": self.plan.wall_thickness, "unit": "m", "step": 0.01, "min": 0.05, "max": 1.0,
                "hint": "Thickness of new walls. Drag the label or type a value.",
            }));
            options.push(json!({
                "kind": "menu", "key": "wall.location", "label": "Location line",
                "value": self.plan.wall_location.label(),
                "hint": "The line you draw new walls on: it stays put when they get thicker or are flipped",
            }));
            options.push(json!({
                "kind": "toggle", "id": "wall.flipnew", "label": "Exterior left",
                "on": self.plan.wall_flip, "icon": "brick-wall",
                "hint": "Which side of the line you draw the exterior face goes on (Space flips it while drawing)",
            }));
        }
        let redrawing = self.plan.outline.as_ref().is_some_and(|o| !o.is_wall());
        if tool.draws_outline() || redrawing {
            use crate::slabtool::SlabMode;
            if tool.draws_outline() {
                options.push(seg(SlabMode::ALL
                    .iter()
                    .enumerate()
                    .map(|(i, m)| {
                        opt(
                            format!("slab.mode:{i}"),
                            m.label(),
                            self.plan.slab_mode == *m,
                            m.hint(),
                        )
                    })
                    .collect()));
            }
            if !tool.draws_outline() || self.plan.slab_mode == SlabMode::Polygon {
                options.push(seg(vec![
                    opt(
                        "slab.arc:0".into(),
                        "Line (L)",
                        !self.plan.slab_arc,
                        "Straight sides",
                    ),
                    opt(
                        "slab.arc:1".into(),
                        "Arc (A)",
                        self.plan.slab_arc,
                        "The next side is an arc: click its end, then a point on it",
                    ),
                ]));
            }
        }
        if tool == Tool::Sketch {
            let now = crate::sketch::shape(ctx);
            options.push(seg(crate::sketch::Shape::ALL
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    opt(
                        format!("sketch.shape:{i}"),
                        s.label(),
                        now == *s,
                        "What the next clicks draw",
                    )
                })
                .collect()));
        }
        options.extend(crate::memberstool::tool_options(&self.plan));
        options.extend(crate::partstool::tool_options(&self.plan));
        if tool == Tool::Footing {
            // like Revit's multiple selection: footings under all the walls
            // and columns picked, in one step
            let n = self.footing_hosts().len();
            options.push(json!({
                "kind": "button", "id": "footing.under", "wide": true,
                "label": match n {
                    0 => "Under selected".to_string(),
                    n => format!("Under {n} selected"),
                },
                "icon": "footing",
                "hint": "Put footings under the selected walls and columns that have none: a strip under each wall, a pad under each column, in one undo step. Partitions thinner than 150 mm are left out unless only they are picked. Select them first, or drag a box over them with this tool.",
            }));
        }
        options.extend(
            crate::objecttool::tool_options(&self.plan)
                .into_iter()
                .map(|mut o| {
                    // the object placed is named, not drawn as an icon
                    if o["id"] == "object:catalogue" {
                        o["wide"] = json!(true);
                    }
                    o
                }),
        );
        if tool == Tool::Detail {
            use creabim_core::DetailKind;
            // the components first, then plain linework: each a group
            let kinds = |range: std::ops::Range<usize>, hint: &str| {
                seg(DetailKind::ALL[range.clone()]
                    .iter()
                    .zip(range)
                    .map(|(k, i)| {
                        opt(
                            format!("detail.kind:{i}"),
                            k.label(),
                            self.plan.details.edit.is_none() && self.plan.details.kind.same(*k),
                            hint,
                        )
                    })
                    .collect())
            };
            options.push(kinds(
                0..DetailKind::COMPONENTS,
                "A detail component: what the next clicks draw",
            ));
            options.push(kinds(
                DetailKind::COMPONENTS..DetailKind::ALL.len(),
                "Plain linework: what the next clicks draw",
            ));
            // the project's symbols, to place; and one made of the selection
            let symbols = creabim_core::detail::symbols(self.doc.model());
            if !symbols.is_empty() {
                options.push(seg(symbols
                    .iter()
                    .enumerate()
                    .map(|(i, (id, name))| {
                        opt(
                            format!("detail.symbol:{i}"),
                            name,
                            self.plan.details.edit.is_none()
                                && self.plan.details.kind
                                    == (DetailKind::Symbol { def: *id }),
                            "Place this symbol: click where it goes, then a point to turn it towards",
                        )
                    })
                    .collect()));
            }
            // a filled region by a click inside a closed outline, too
            if matches!(self.plan.details.kind, DetailKind::Region { .. }) {
                options.push(json!({
                    "kind": "button", "id": "cmdline:HATCH", "icon": "hash", "label": "Pick inside",
                    "hint": "Fill the area round a point you click: closed linework or a room. Its hatch is the one chosen here",
                }));
            }
            options.push(json!({
                "kind": "button", "id": "detail.makesymbol", "icon": "copy", "label": "Make symbol",
                "hint": "Make a symbol of the linework selected, to place again and again",
            }));
            // editing what is drawn, in place of drawing
            let d = &self.plan.details;
            options.push(seg(crate::detailtool::DraftEdit::ALL
                .iter()
                .enumerate()
                .map(|(i, e)| {
                    opt(
                        format!("detail.edit:{i}"),
                        e.label(),
                        d.edit == Some(*e),
                        e.hint(),
                    )
                })
                .collect()));
            if let Some(edit) = d.edit {
                use crate::detailtool::DraftEdit as E;
                let mut number = |key: &str,
                                  label: &str,
                                  value: f64,
                                  unit: &str,
                                  step: f64,
                                  max: f64,
                                  hint: &str| {
                    options.push(json!({
                        "kind": "number", "key": key, "label": label, "value": value,
                        "unit": unit, "step": step, "min": 0.0, "max": max, "hint": hint,
                    }));
                };
                match edit {
                    E::Fillet => number(
                        "detail.radius",
                        "Radius",
                        d.radius,
                        "m",
                        0.005,
                        100.0,
                        "The radius of the rounded corner; 0 makes a sharp corner",
                    ),
                    E::Chamfer => number(
                        "detail.chamfer",
                        "Distance",
                        d.chamfer,
                        "m",
                        0.005,
                        100.0,
                        "How far back from the corner each line is cut",
                    ),
                    E::Offset => number(
                        "detail.offset",
                        "Distance",
                        d.offset,
                        "m",
                        0.005,
                        1000.0,
                        "How far to the side the copy is made",
                    ),
                    E::Array => {
                        number(
                            "detail.across",
                            "Columns",
                            d.across as f64,
                            "",
                            1.0,
                            200.0,
                            "How many across",
                        );
                        number(
                            "detail.stepx",
                            "Step",
                            d.step.x,
                            "m",
                            0.05,
                            1000.0,
                            "From one column to the next",
                        );
                        number(
                            "detail.up",
                            "Rows",
                            d.up as f64,
                            "",
                            1.0,
                            200.0,
                            "How many up",
                        );
                        number(
                            "detail.stepy",
                            "Step",
                            d.step.y,
                            "m",
                            0.05,
                            1000.0,
                            "From one row to the next",
                        );
                    }
                    E::Polar => {
                        number(
                            "detail.count",
                            "Count",
                            d.count as f64,
                            "",
                            1.0,
                            360.0,
                            "How many round the centre, the first included",
                        );
                        number(
                            "detail.angle",
                            "Angle",
                            d.angle,
                            "°",
                            5.0,
                            360.0,
                            "The angle they are spread over; 360 goes all the way round",
                        );
                    }
                    E::Trim | E::Extend => {}
                }
            }
            let drawing = self.plan.details.edit.is_none();
            if let (true, Some((shape, pen))) = (drawing, self.plan.details.kind.as_draft()) {
                options.push(seg(creabim_core::LinePen::ALL
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        opt(
                            format!("detail.pen:{i}"),
                            p.label(),
                            pen == *p,
                            "The pen the line is drawn in",
                        )
                    })
                    .collect()));
                // the layer and line type new linework takes
                let table = creabim_core::detail::layers(self.doc.model());
                if !table.layers.is_empty() {
                    let current = self.plan.details.layer.clone();
                    let mut names = vec![opt(
                        "detail.layer:0".to_string(),
                        "No layer",
                        current.is_none(),
                        "The drafting layer the line goes on",
                    )];
                    names.extend(table.layers.iter().enumerate().map(|(i, l)| {
                        opt(
                            format!("detail.layer:{}", i + 1),
                            &l.name,
                            current.as_deref() == Some(l.name.as_str()),
                            "The drafting layer the line goes on",
                        )
                    }));
                    options.push(seg(names));
                }
                let linetype = self.plan.details.linetype;
                let mut types = vec![opt(
                    "detail.linetype:0".to_string(),
                    "By layer",
                    linetype.is_none(),
                    "The line type: its layer's, or its pen's",
                )];
                types.extend(
                    creabim_core::LineType::ALL
                        .iter()
                        .enumerate()
                        .map(|(i, t)| {
                            opt(
                                format!("detail.linetype:{}", i + 1),
                                t.label(),
                                linetype == Some(*t),
                                "How the line is broken along its length",
                            )
                        }),
                );
                options.push(seg(types));
                if let creabim_core::DraftShape::Polygon { sides } = shape {
                    options.push(json!({
                        "kind": "number", "key": "detail.sides", "label": "Sides",
                        "value": sides, "step": 1.0, "min": 3.0, "max": 64.0,
                        "hint": "How many sides the polygon has",
                    }));
                }
            }
            if drawing && self.plan.details.kind.has_width() {
                options.push(json!({
                    "kind": "number", "key": "detail.width", "label": "Width",
                    "value": self.plan.details.width, "unit": "m", "step": 0.005, "min": 0.0, "max": 5.0,
                    "hint": "How wide the component is across its path: a batt's thickness, a course's depth",
                }));
            }
        }
        if tool == Tool::Camera {
            options.push(json!({
                "kind": "number", "key": "camera.height", "label": "Eye height",
                "value": self.plan.details.camera_height, "unit": "m", "step": 0.05, "min": 0.0, "max": 100.0,
                "hint": "How high above the plan's level the camera stands, and what it looks at",
            }));
            options.push(json!({
                "kind": "number", "key": "camera.fov", "label": "Angle",
                "value": self.plan.details.camera_fov, "unit": "°", "step": 5.0, "min": 5.0, "max": 150.0,
                "hint": "How wide the camera sees, across: 60° is a usual lens, 90° a wide one",
            }));
        }
        if tool == Tool::Callout {
            options.push(seg(crate::detailtool::CALLOUT_SCALES
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    opt(
                        format!("callout.scale:{i}"),
                        &format!("1:{s:.0}"),
                        self.plan.details.callout_scale == *s,
                        "The scale of the detail view the box makes",
                    )
                })
                .collect()));
        }
        if tool == Tool::Note {
            options.push(json!({
                "kind": "toggle", "id": "note.leader", "label": "Leader",
                "on": self.plan.anno.leader, "icon": "arrow-up-right",
                "hint": "Draw an arrow to what the note is about: click its point first, then the text",
            }));
        }
        options.extend(self.drafting_options());
        // the Grid tool's grid system
        options.extend(
            self.grid_vis_options()
                .into_iter()
                .filter(|o| o["key"] == "gridgroups"),
        );
        while options.last().is_some_and(|o| o["kind"] == "sep") {
            options.pop();
        }
        // Select's own tools (MU39, option B): the shape a drag takes, how
        // it joins what is selected, in Edit mode what a click picks, and
        // the Select menu; the hint names what is selected
        let mut hint = tool.hint().to_string();
        if tool == Tool::Select {
            let iseg = |items: Vec<(String, &str, bool, &str)>| {
                json!({"kind": "seg", "items": items
                    .into_iter()
                    .map(|(id, icon, on, h)| json!({"id": id, "label": "", "icon": icon, "on": on, "hint": h}))
                    .collect::<Vec<_>>()})
            };
            use crate::boxsel::{Combine as C, Shape as S};
            let shape = crate::boxsel::shape();
            let mut sel_opts = vec![iseg(vec![
                ("sel.shape:0".into(), "sel-box", shape == S::Box, "Box (B): drag a box; left to right takes what is inside, right to left what it touches"),
                ("sel.shape:1".into(), "sel-circle", shape == S::Circle, "Circle: drag out a circle; it takes what it touches"),
                ("sel.shape:2".into(), "sel-lasso", shape == S::Lasso, "Lasso: draw round what to take"),
            ])];
            let how = crate::boxsel::combine();
            sel_opts.push(iseg(vec![
                (
                    "sel.combine:0".into(),
                    "sel-new",
                    how == C::New,
                    "New: what you take replaces the selection",
                ),
                (
                    "sel.combine:1".into(),
                    "sel-add",
                    how == C::Add,
                    "Add (Shift): what you take joins the selection",
                ),
                (
                    "sel.combine:2".into(),
                    "sel-sub",
                    how == C::Subtract,
                    "Subtract (Ctrl): what you take leaves the selection",
                ),
                (
                    "sel.combine:3".into(),
                    "sel-invert",
                    how == C::Invert,
                    "Invert: what you take flips, in or out",
                ),
                (
                    "sel.combine:4".into(),
                    "sel-intersect",
                    how == C::Intersect,
                    "Intersect: keep only what is both selected and taken",
                ),
            ]));
            if self.plan.edit.is_some() {
                let k = crate::handles::pick();
                sel_opts.push(iseg(vec![
                    (
                        "sel.pick:1".into(),
                        "pick-vertex",
                        k == 1,
                        "Points (1): corners, ends, vertices",
                    ),
                    (
                        "sel.pick:2".into(),
                        "pick-edge",
                        k == 2,
                        "Edges (2): sides, edges, jambs",
                    ),
                    (
                        "sel.pick:3".into(),
                        "pick-face",
                        k == 3,
                        "Faces (3): faces, tops, undersides",
                    ),
                ]));
            }
            // the box's shape and the rest are in the Select menu now
            let _ = sel_opts;
            hint = self.selection_hint();
        }
        let head = json!({
            "label": tool.label(), "icon": tool_icon(tool), "hint": hint,
            "help": crate::help::tool_page(tool), "trail": tool == Tool::Select,
        });
        (head, options)
    }

    /// What the left, middle and right buttons do over the view the
    /// pointer was last in, for the status bar (MU39).
    fn mouse_hints(&self) -> Value {
        // as Blender's status bar: they change while Shift, Ctrl or Alt
        // is held, to what the buttons then do (MU39)
        let m = MODS.load(std::sync::atomic::Ordering::Relaxed);
        let (shift, ctrl, alt) = (m & 1 != 0, m & 2 != 0, m & 4 != 0);
        let in_2d = self.last_in_2d;
        let classic = self.shell.settings.navigation == "classic";
        let select = self.plan.tool == Tool::Select;
        let editing = self.plan.edit.is_some();
        let (left, middle, right): (String, &str, &str) = if self.plan.modal.is_some() {
            (
                if ctrl { "Place, snapping" } else { "Place" }.into(),
                if in_2d { "Pan" } else { "Rotate view" },
                "Cancel",
            )
        } else if ctrl {
            (
                if select {
                    "Take away"
                } else {
                    self.plan.tool.label()
                }
                .into(),
                "Zoom",
                "Menu",
            )
        } else if shift {
            (
                if editing {
                    "Pick more"
                } else if select {
                    "Add to selection"
                } else {
                    self.plan.tool.label()
                }
                .into(),
                "Pan",
                if in_2d { "Menu" } else { "Place pivot" },
            )
        } else if alt && !in_2d {
            ("Rotate view".into(), "Rotate view", "Menu")
        } else {
            (
                if editing {
                    "Pick a point".into()
                } else if select {
                    "Select".into()
                } else {
                    self.plan.tool.label().to_string()
                },
                match (in_2d, classic) {
                    (true, _) | (false, true) => "Pan",
                    (false, false) => "Rotate view",
                },
                if select { "Menu" } else { "Back" },
            )
        };
        json!([
            {"b": "l", "label": left},
            {"b": "m", "label": middle},
            {"b": "r", "label": right},
        ])
    }

    /// The tool bar's hint while Select is the tool: what is selected and
    /// what keys do to it, or how to select (MU39).
    fn selection_hint(&self) -> String {
        let model = self.doc.model();
        let ids = self.selection.all();
        match ids.len() {
            0 => "Click or drag to select. Shift adds, Ctrl takes away. Ctrl+A all, Alt+A or Esc none."
                .into(),
            1 => {
                let id = ids[0];
                format!(
                    "{} · M move · R rotate · Shift+A all of its type",
                    crate::hoverpick::describe(model, id)
                )
            }
            n => {
                let mut kinds: Vec<(String, usize)> = vec![];
                for e in ids.iter().filter_map(|i| model.get(*i)) {
                    let k = crate::app::kind_word(&e.kind).to_string();
                    match kinds.iter_mut().find(|(w, _)| *w == k) {
                        Some((_, c)) => *c += 1,
                        None => kinds.push((k, 1)),
                    }
                }
                let list: Vec<String> = kinds
                    .iter()
                    .map(|(k, c)| format!("{c} {}", crate::app::plural(k, *c)))
                    .collect();
                format!("{n} selected: {} · M move · R rotate", list.join(", "))
            }
        }
    }

    /// The Select menu of the tool bar (MU39).
    fn select_menu_items(&self) -> Vec<Item> {
        let some = !self.selection.is_empty();
        let mut items = vec![
            self.cmd_item(Command::SelectAll),
            self.cmd_item(Command::SelectNone),
            Item::new("sel.invert", "Invert")
                .hint("Select what is not selected, and drop what is"),
            Item::Separator,
            Item::new("sel.shape:0", "Box select").key("B").icon("sel-box"),
            Item::new("sel.shape:1", "Circle select").icon("sel-circle"),
            Item::new("sel.shape:2", "Lasso select").icon("sel-lasso"),
            Item::Separator,
            Item::new("sel.linked", "Select linked")
                .enabled(some)
                .hint("Add what is joined to the selection: walls meeting it, the doors and windows in it"),
            Item::new("sel.random", "Select random")
                .enabled(some)
                .hint("Keep about half of the selection, picked at random: to thin out a row"),
        ];
        // every kind the project holds, without a selection first (MU39)
        let mut kinds: Vec<(&'static str, usize)> = vec![];
        for id in self.selectable_ids() {
            if let Some(e) = self.doc.model().get(id) {
                let k = crate::app::kind_word(&e.kind);
                match kinds.iter_mut().find(|(w, _)| *w == k) {
                    Some((_, n)) => *n += 1,
                    None => kinds.push((k, 1)),
                }
            }
        }
        kinds.sort_by_key(|k| k.0);
        let by_kind: Vec<Item> = kinds
            .into_iter()
            .map(|(k, n)| {
                let word = crate::app::plural(k, 2);
                let mut c = word.chars();
                let label = c
                    .next()
                    .map_or(String::new(), |f| f.to_uppercase().chain(c).collect());
                Item::new(format!("sel.kind:{k}"), format!("{label} ({n})"))
            })
            .collect();
        if !by_kind.is_empty() {
            items.push(Item::sub("All by type", by_kind).icon("layers"));
        }
        // (Select similar is a submenu of its own already)
        items.extend(self.similar_items());
        items
    }

    /// The quick help the ? by the tool's name opens: what the tool is and
    /// how to use it, in a few lines, and its page in the guide.
    fn tool_quick_help(&self) -> Value {
        let tool = self.plan.tool;
        let page = crate::help::tool_page(tool);
        let mut lines = crate::help::quick(page);
        // a page that opens with what it is: then how to use the tool
        if lines.len() < 2 {
            lines.push(tool.hint().to_string());
        }
        json!({
            "title": format!("{} tool", tool.label()), "icon": tool_icon(tool),
            "keys": "F1", "lines": lines, "page": page,
        })
    }

    fn top_state(&self, ctx: &egui::Context) -> Value {
        let quick: Vec<Value> = [
            Some(Command::Undo),
            Some(Command::Redo),
            None,
            Some(Command::Move),
            Some(Command::Rotate),
            Some(Command::Scale),
            Some(Command::Duplicate),
            None,
            Some(Command::Copy),
            Some(Command::Cut),
            Some(Command::Paste),
            Some(Command::Delete),
            None,
            Some(Command::Hide),
            Some(Command::Isolate),
            Some(Command::ShowAll),
        ]
        .into_iter()
        .map(|c| match c {
            Some(c) => match self.cmd_item(c) {
                Item::Action {
                    id,
                    label,
                    shortcut,
                    enabled,
                    icon,
                    ..
                } => json!({"id": id, "label": label, "key": shortcut, "enabled": enabled, "icon": icon}),
                _ => Value::Null,
            },
            None => Value::Null,
        })
        .collect();
        // Split beside the other edits (MU39), its own picture
        let mut quick = quick;
        if let Some(i) = quick
            .iter()
            .position(|q| q["id"] == "ctx:Duplicate" || q["label"] == "Duplicate")
        {
            quick.insert(
                i + 1,
                json!({"id": "split", "label": "Split", "key": "", "enabled": !self.selection.is_empty(), "icon": "split"}),
            );
        }
        let tab = self
            .shell
            .settings
            .tools_tab
            .min(crate::tooltabs::TABS.len() - 1);
        let unusable = |t: Tool| self.tool_unusable(t);
        let tool = |t: Tool| {
            let i = Tool::ALL.iter().position(|x| *x == t).unwrap_or(0);
            let off = unusable(t);
            let hint = match off {
                Some(why) => format!("{} (not here: {why})", t.hint()),
                None => t.hint().to_string(),
            };
            json!({
                "kind": "tool", "id": format!("tool:{i}"), "label": t.label(), "hint": hint,
                "off": off.is_some(),
                // while Move, Rotate and the rest wait or run, it is
                // their button that is lit, not Select's (MU19)
                "icon": tool_icon(t),
                "active": self.plan.tool == t
                    && !(t == Tool::Select && (self.plan.armed.is_some() || self.plan.modal.is_some())),
            })
        };
        let mut tools: Vec<Value> = crate::tooltabs::ALWAYS.iter().map(|t| tool(*t)).collect();
        tools.push(json!({"kind": "sep"}));
        for e in crate::tooltabs::entries(tab) {
            use crate::tooltabs::Entry;
            tools.push(match e {
                Entry::Tool(t) => tool(t),
                Entry::Act {
                    id,
                    label,
                    icon,
                    hint,
                } => json!({
                    "kind": "act", "id": id, "label": label, "hint": hint, "icon": icon,
                    "active": false,
                }),
                Entry::Menu {
                    key,
                    label,
                    icon,
                    hint,
                } => json!({
                    "kind": "menu", "key": key, "label": label, "hint": hint, "icon": icon,
                    "open": self.popup_key().as_deref() == Some(key),
                }),
                Entry::Sep => json!({"kind": "sep"}),
                Entry::LayerCombo => {
                    let table = creabim_core::detail::layers(self.doc.model());
                    let cur = self.plan.details.layer.clone();
                    let colour = cur
                        .as_deref()
                        .and_then(|n| table.effective(n))
                        .and_then(|l| l.color)
                        .map(|[r, g, b]| format!("rgb({r},{g},{b})"))
                        .unwrap_or_else(|| "#000".into());
                    json!({
                        "kind": "combo", "key": "layers.current",
                        "value": cur.unwrap_or_else(|| "0 (no layer)".into()),
                        "color": colour,
                        "hint": "The current drafting layer: what you draw goes on it. Click to pick another",
                        "open": self.popup_key().as_deref() == Some("layers.current"),
                    })
                }
            });
        }
        let tabs: Vec<Value> = crate::tooltabs::TABS
            .iter()
            .enumerate()
            .map(|(i, t)| json!({"id": format!("tab:{i}"), "label": t, "on": i == tab}))
            .collect();
        let (tool_head, tool_options, options, more) = self.option_strip(ctx);
        let strip = self.strip_shown(ctx);
        json!({
            "strip": strip,
            "theme": self.theme(),
            "popup": self.popup_key(),
            "menus": (["File", "Edit", "View", "Select", "Create", "Annotation", "Disegna", "Modifica", "Strumenti", "Materials", "Window", "Help"].map(|m| json!({"name": m, "key": format!("menu:{m}")}))),
            "quick": quick,
            // the selection count is in the status bar, where it belongs
            "doc": {
                "name": file_label(&self.path),
                "path": self.path,
                "unsaved": self.unsaved(),
                "note": "",
            },
            "app": {"key": "menu:Volumen", "label": "Volumen"},
            "right": [{
                "kind": "menu", "key": "workspaces", "label": "", "value": self.areas.workspace,
                "icon": "workspace", "big": true,
                "hint": "Workspace: named layouts of view areas (Ctrl+PgUp and Ctrl+PgDn step through them)",
            }],
            "tabs": tabs,
            "tools": tools,
            "tool": tool_head,
            "tool_options": tool_options,
            "options": options,
            "more": more,
        })
    }

    /// Is the tool options strip shown? Not for Select with nothing in it
    /// to set: a line that only said how to select.
    pub(super) fn strip_shown(&self, ctx: &egui::Context) -> bool {
        if self.plan.tool != crate::planview::Tool::Select || self.plan.modal.is_some() {
            return true;
        }
        let (_, tool_options, options, _) = self.option_strip(ctx);
        !tool_options.is_empty() || !options.is_empty()
    }

    pub(super) fn top_h(&self, ctx: &egui::Context) -> f32 {
        if self.shell.web.is_some() && !self.strip_shown(ctx) {
            TOP_H_SHORT
        } else {
            TOP_H
        }
    }

    /// The tool options strip: the tool's head and options, the view's
    /// options, each keyed and marked compact or for the More menu as the
    /// page last measured them, and how many are in More.
    pub(super) fn option_strip(
        &self,
        ctx: &egui::Context,
    ) -> (Value, Vec<Value>, Vec<Value>, usize) {
        let (tool_head, mut tool_options) = self.tool_strip(ctx);
        // docked, each area's header has its view's controls
        let mut options = if self.placement == PlanPlacement::Docked {
            vec![]
        } else {
            self.view_options()
        };
        // lengths show and take the project's units; what is typed is read here
        for o in tool_options.iter_mut().chain(options.iter_mut()) {
            if o["kind"] == "number" && o["unit"] == "m" {
                let v = o["value"].as_f64().unwrap_or(0.0);
                o["text"] = json!(crate::units::len(v));
                o["unit"] = json!("");
            }
        }
        crate::optionbar::prepare(&mut tool_options, false);
        crate::optionbar::prepare(&mut options, true);
        let more =
            crate::optionbar::place(&mut tool_options, &mut options, self.shell.bar.as_ref());
        (tool_head, tool_options, options, more)
    }

    /// The active view's settings, at the right of the tool options strip.
    pub(super) fn view_options(&self) -> Vec<Value> {
        let mut options = vec![];
        if let Some((label, value, unit, _)) = self.view_number() {
            let (step, min, max) = if unit == "°" {
                (1.0, -89.0, 89.0)
            } else {
                (0.05, 0.1, 200.0)
            };
            options.push(json!({
                "kind": "number", "key": "view.number", "label": label, "value": value,
                "unit": unit, "step": step, "min": min, "max": max,
                "hint": "For the view shown in the 2D pane",
            }));
            if let Some(v) = self.active_view.and_then(|id| self.view(id)) {
                if matches!(
                    v.kind,
                    ViewKind::Plan { .. } | ViewKind::Section { .. } | ViewKind::Axonometric { .. }
                ) {
                    if matches!(v.kind, ViewKind::Section { .. }) {
                        options.push(json!({
                            "kind": "toggle", "id": "view.ranges", "label": "Plan ranges",
                            "icon": "view-range", "on": self.plan.plan_ranges,
                            "hint": "Each floor plan's cut and view depth as a band: drag their grips to change them (MU34)",
                        }));
                    }
                    options.push(json!({
                        "kind": "menu", "key": "viewstyle", "label": "Style",
                        "value": v.style.label(), "icon": view_style_icon(v.style),
                        "hint": "How this view draws, on its sheets too: hidden line, shaded with edges, wireframe (every edge, the hidden ones too) or white model (white surfaces, dark cuts, soft sun shadows)",
                    }));
                }
                options.push(json!({
                    "kind": "toggle", "id": "view.reveal", "label": "Hidden",
                    "on": v.show_hidden, "icon": "hidden-elements",
                    "hint": "Show elements hidden inside others (a beam in a wall) with dashed lines",
                }));
                options.push(json!({
                    "kind": "toggle", "id": "view.colour", "label": "In colour",
                    "on": v.show_hidden && v.hidden_in_colour, "icon": "hidden-colour",
                    "hint": "For detailing: hidden elements in their material colours, see-through over what hides them",
                }));
                if let Some(id) = self.active_view {
                    options.push(json!({
                        "kind": "toggle", "id": "view.xray", "label": "X-ray",
                        "on": self.plan.xray.contains(&id), "icon": "xray", "shortcut": "Alt+Z",
                        "hint": "X-ray this view while working (Alt+Z over it): walls, slabs and roofs see-through, what is inside them solid and clicked first",
                    }));
                }
            }
            if self.active_plan().is_some() {
                options.push(json!({
                    "kind": "toggle", "id": "view.tempdims", "label": "Temporary dimensions",
                    "icon": "dimension", "on": !self.plan.temp_dims_off,
                    "hint": "The blue dimensions by what you select: on, they show and can be typed into; off, none show (MU21)",
                }));
            }
            // the grid behind the drawing, on or off for every drawing
            // (MU40: some prefer plain paper)
            options.push(json!({
                "kind": "toggle", "id": "view.grid", "label": "Grid",
                "icon": "grid-3x3", "on": self.shell.settings.plan_grid,
                "hint": "The light grid behind drawings: off for plain paper. For every plan, section and detail",
            }));
            options.push(json!({
                "kind": "toggle", "id": "view.axes", "label": "X and Y axes",
                "icon": "move", "on": self.shell.settings.axis_lines,
                "hint": "The red X and green Y lines through the origin, in plans and in the 3D view",
            }));
            if let Some(v) = self
                .active_view
                .and_then(|id| self.view(id))
                .filter(|v| matches!(v.kind, ViewKind::Plan { .. } | ViewKind::Section { .. }))
            {
                options.push(json!({
                    "kind": "toggle", "id": "view.walloutline", "label": "Walls: outline only",
                    "icon": "square", "on": v.graphics.walls_outlined(v.scale),
                    "hint": "Each wall drawn as one mass with only its outline, no lines between its layers: a cleaner drawing at 1:200 and 1:500",
                }));
            }
            if self
                .active_view
                .and_then(|id| self.view(id))
                .is_some_and(|v| matches!(v.kind, ViewKind::Plan { .. }))
            {
                options.push(json!({
                    "kind": "button", "id": "view.north", "label": "North arrow", "icon": "north-arrow",
                    "hint": "A small north arrow in this plan, turned to the project's true north",
                }));
            }
            options.push(json!({
                "kind": "button", "id": "view.tag", "label": "Tag openings", "icon": "tag",
                "hint": "Tag every door and window in this view that has no tag yet",
            }));
            if self.active_plan().is_some() {
                options.push(json!({
                    "kind": "button", "id": "view.tagfixtures", "label": "Tag fixtures", "icon": "fixtures",
                    "hint": "Tag every socket, switch, light, drain, radiator and other fixture on this plan with its type's mark",
                }));
                let shown = self.active_view.and_then(|id| self.view(id)).cloned();
                let (ceiling, colours) = shown
                    .as_ref()
                    .map_or((false, false), |v| (v.ceiling_plan, v.room_colours));
                options.push(json!({
                    "kind": "button", "id": "view.tagrooms", "label": "Tag rooms", "icon": "room",
                    "hint": "Tag every room on this plan that has no tag here yet",
                }));
                options.push(json!({
                    "kind": "toggle", "id": "view.roomtags", "label": "Show room tags",
                    "on": shown.as_ref().is_some_and(|v| v.shows_room_tags()), "icon": "tag",
                    "hint": "Draw this view's room tags. Off by default in detail and callout views, where they come out tiny",
                }));
                options.push(json!({
                    "kind": "toggle", "id": "view.ceiling", "label": "Ceiling plan",
                    "on": ceiling, "icon": "ceiling",
                    "hint": "A reflected ceiling plan: the ceilings, their grids and what hangs from them, not the floor and furniture",
                }));
                options.push(json!({
                    "kind": "toggle", "id": "view.rooms", "label": "Room colours",
                    "on": colours, "icon": "colour-scheme",
                    "hint": "Fill each room with a colour of its own, the same in every view",
                }));
            }
        }
        if let Some((view, level)) = self.active_plan() {
            let u = self.view(view).map(|v| v.underlay).unwrap_or_default();
            let value = self
                .underlay_choices(level)
                .into_iter()
                .find(|c| c.0 == u)
                .map_or("None".to_string(), |c| c.1);
            options.push(json!({
                "kind": "menu", "key": "underlay", "label": "Underlay", "value": value,
                "icon": "layers", "hint": "Show another level faintly under this plan, to trace and snap to",
            }));
        }
        options.extend(
            self.grid_vis_options()
                .into_iter()
                .filter(|o| o["key"] != "gridgroups" && o["kind"] != "sep"),
        );
        if self
            .active_view
            .and_then(|id| self.view(id))
            .is_some_and(|v| matches!(v.kind, ViewKind::Schedule { .. }))
        {
            options.push(json!({
                "kind": "button", "id": "sched.csv", "label": "Export CSV", "icon": "table-2",
                "hint": "Save this table as a CSV file beside the project",
            }));
            options.push(json!({
                "kind": "button", "id": "sched.xlsx", "label": "Export Excel", "icon": "sheet",
                "hint": "Save every schedule as one Excel workbook beside the project: a summary, then a sheet for each",
            }));
        }
        if self.active_view.is_some_and(|id| self.is_sheet(id)) {
            // compose
            options.push(json!({
                "kind": "menu", "key": "placeview", "label": "", "value": "Place view…",
                "icon": "place-view", "hint": "Put a view on this sheet", "wide": true,
            }));
            // paper marks: what belongs to the sheet, not to a view (MU22)
            options.push(json!({"kind": "sep"}));
            options.push(json!({
                "kind": "button", "id": "sheet.text", "label": "Text", "icon": "text",
                "hint": "Text on the sheet: click where it goes (N)",
            }));
            options.push(json!({
                "kind": "button", "id": "sheet.picture", "label": "Picture", "icon": "image",
                "hint": "A picture on the sheet: a collage, site context, a mood board (PNG, JPEG; an SVG stays crisp). Drag its grips to size it",
            }));
            options.push(json!({
                "kind": "button", "id": "sheet.north", "label": "North arrow", "icon": "north-arrow",
                "hint": "A north arrow, turned to the project's north; drag it where it goes",
            }));
            options.push(json!({
                "kind": "button", "id": "sheet.scalebar", "label": "Scale bar", "icon": "scale-bar",
                "hint": "A scale bar at the sheet's drawing scale; drag it where it goes",
            }));
            options.push(json!({
                "kind": "button", "id": "sheet.cloud", "label": "Revision cloud", "icon": "revision-cloud",
                "hint": "A revision cloud round a change, with the next revision letter",
            }));
            options.push(json!({
                "kind": "button", "id": "sheet.keyplan", "label": "Key plan", "icon": "map",
                "hint": "A small plan of the whole building by the title block, at 1:500, without dimensions, tags or notes",
            }));
            options.push(json!({
                "kind": "button", "id": "sheet.revtable", "label": "Revisions table", "icon": "table-2",
                "hint": "The sheet's revisions table: a row for each revision cloud on it",
            }));
            options.push(json!({
                "kind": "toggle", "id": "sheet.guides", "label": "Guides", "icon": "guides",
                "on": self.plan.sheet_guides,
                "hint": "Rulers along the sheet's edges to drag guides out of; marks, notes and views snap to the guides. Off, they hide and nothing snaps to them",
            }));
            // output
            options.push(json!({"kind": "sep"}));
            options.push(json!({
                "kind": "button", "id": "sheet.pdf", "label": "Sheet as PDF", "icon": "file-text",
                "hint": "This sheet as a PDF (Ctrl+P); all or chosen sheets: File › Export › Sheets as PDF (Ctrl+Shift+P)",
            }));
            // the sheet as it prints, on white, while the paper is dark (MU21)
            options.push(json!({
                "kind": "toggle", "id": "sheet.preview", "label": "Print preview",
                "icon": "print-preview", "on": self.print_preview,
                "hint": "Show the sheet as it prints, on white paper; off, it follows the drawing paper (dark or light)",
            }));
        }
        options
    }

    /// The states of the bands drawn by web panes every frame: the top
    /// band, the left column (kept, see [`CreaBimApp::left_state`]), the
    /// status bar and the 3D view's navigation buttons (in that order).
    pub(crate) fn pane_states(&self, ctx: &egui::Context) -> [PaneState; 4] {
        [
            {
                let _p = crate::app::Perf::new("top_state");
                PaneState::Made(self.top_state(ctx))
            },
            {
                let _p = crate::app::Perf::new("left_state");
                self.left_cached(|l| PaneState::Kept {
                    version: l.version,
                    text: l.text.clone(),
                })
            },
            PaneState::Made(self.status_state()),
            PaneState::Made(self.nav_state()),
        ]
    }

    /// The left column's tree, built again only when what it shows can
    /// have changed (W-1): the elements listed (in or out, renamed, of
    /// another class or type: [`creabim_core::Model::listing_revision`]),
    /// their marks, the selection, the active view and the column's own
    /// settings. A move, a drag, a new height leave it as it was, unless
    /// a mark numbered by place changes with them.
    fn left_state(&self) -> Value {
        self.left_cached(|l| l.value.clone())
    }

    /// `f` of the left column's tree kept, made again first if what it
    /// shows changed (see [`CreaBimApp::left_state`]). Whenever it is
    /// made again it is written out once, with a new version (W-2): the
    /// pane is sent it only when the version is new and the text too.
    fn left_cached<R>(&self, f: impl FnOnce(&LeftCache) -> R) -> R {
        let model = self.doc.model();
        let same = |k: &LeftKey| {
            k.doc == self.doc.id()
                && k.listed == model.listing_revision()
                && k.selection == self.selection
                && k.active_view == self.active_view
                && k.folded == self.shell.settings.left_folded
                && k.theme == self.theme()
                && k.profile == self.profiles.current
        };
        LEFT_CACHE.with(|c| {
            let mut c = c.borrow_mut();
            let kept = c.as_ref().is_some_and(|l| same(&l.key));
            match c.as_mut() {
                Some(l) if kept && l.revision == model.revision() => {}
                Some(l) if kept => {
                    // the same listing: only the marks numbered by place
                    // can have changed
                    let marks = Marks::of(model);
                    if marks != l.marks {
                        l.marks = marks;
                        l.made(self.left_state_now(&l.marks));
                    }
                    l.revision = model.revision();
                }
                _ => {
                    let marks = Marks::of(model);
                    let value = self.left_state_now(&marks);
                    let key = LeftKey {
                        doc: self.doc.id(),
                        listed: model.listing_revision(),
                        selection: self.selection.clone(),
                        active_view: self.active_view,
                        folded: self.shell.settings.left_folded,
                        theme: self.theme(),
                        profile: self.profiles.current.clone(),
                    };
                    let mut l = LeftCache {
                        key,
                        revision: model.revision(),
                        marks,
                        value: Value::Null,
                        text: Arc::from(""),
                        version: 0,
                    };
                    l.made(value);
                    *c = Some(l);
                }
            }
            let l = c.as_ref().expect("made above");
            // in tests, what was kept is what building it again gives
            // (benches turn the check off, as the reference index's)
            #[cfg(test)]
            if creabim_core::model::verifying_index() {
                let fresh = self.left_state_now(&Marks::of(model));
                assert!(l.value == fresh, "the left column kept is out of date");
                assert!(
                    l.text.as_ref() == fresh.to_string().as_str(),
                    "its text is out of date"
                );
            }
            f(l)
        })
    }

    fn left_state_now(&self, marks: &Marks) -> Value {
        let model = self.doc.model();
        // the search finds elements by their marks (D01, W05) too; objects
        // share their type's mark, the types numbered once, not once per
        // object row (W-1: 25 ms of the 28 with 10,000 lines)
        let mark = |e: &Element| match &e.kind {
            ElementKind::Object(_) => creabim_core::marks::object_mark_among(&marks.types, e),
            _ => marks.numbered.get(&e.id).cloned(),
        };
        let row = |e: &Element, opens: bool| {
            json!({
                "id": e.id.0.to_string(), "name": e.name, "icon": icon_name(Icon::of(e)),
                "mark": mark(e),
                "sel": self.selection.contains(e.id),
                "active": opens && self.active_view == Some(e.id),
                "hint": if opens {
                    format!("{}: click to open", e.name)
                } else if matches!(e.kind, ElementKind::ElementType(_)) {
                    format!("{}: double-click to see it on its own, in 3D, plan and section", e.name)
                } else {
                    format!("{}: double-click to frame it in the 3D view", e.name)
                },
            })
        };
        // views by kind, plans in their levels' order; drag a row to move it
        let mut out: Vec<Value> = crate::browser::view_groups(model)
            .into_iter()
            .map(|(g, ids)| {
                let rows: Vec<Value> = ids
                    .iter()
                    .filter_map(|id| model.get(*id))
                    .map(|e| row(e, true))
                    .collect();
                let manual = crate::browser::is_manual(model, g);
                let icon = match g {
                    crate::browser::ViewGroup::Plans => "map",
                    crate::browser::ViewGroup::Views3d => "view-3d",
                    crate::browser::ViewGroup::Sections => "scissors-line-dashed",
                    crate::browser::ViewGroup::Elevations => "elevation",
                    crate::browser::ViewGroup::Details => "callout",
                    crate::browser::ViewGroup::Schedules => "table-2",
                };
                let mut acts = vec![];
                if manual {
                    acts.push(json!({
                        "id": format!("browser.sort:{}", g.key()),
                        "icon": "sort-by-level",
                        "hint": match g {
                            crate::browser::ViewGroup::Plans => "Sort by level: put the plans back in the order of their levels, lowest first".to_string(),
                            _ => format!("{}: undo the order you dragged them into", g.auto_label()),
                        },
                    }));
                }
                json!({
                    "key": g.key(), "title": g.title(), "icon": icon, "open": true,
                    "rows": rows, "acts": acts, "sortable": true,
                    "note": if manual { "Your order" } else if g == crate::browser::ViewGroup::Plans { "By level" } else { "" },
                })
            })
            .collect();
        let mut groups: Vec<(String, Vec<&Element>)> = vec![];
        for e in model.iter() {
            if matches!(e.kind, ElementKind::Units(_) | ElementKind::View(_)) {
                continue;
            }
            let class = class_of(e);
            match groups.iter_mut().find(|(c, _)| *c == class) {
                Some((_, v)) => v.push(e),
                None => groups.push((class, vec![e])),
            }
        }
        let rank = |c: &str| match c {
            "View" => 0,
            "Sheet" => 1,
            "IfcBuildingStorey" => 2,
            _ => 3,
        };
        groups.sort_by_key(|(c, _)| rank(c));
        let groups: Vec<Value> = groups
            .into_iter()
            .map(|(class, items)| {
                let opens = class == "Sheet";
                let mut items = items;
                if class == "IfcBuildingStorey" {
                    // levels from the top down, as in a section
                    let z = |e: &Element| model.level(e.id).map_or(0.0, |l| l.elevation);
                    items.sort_by(|a, b| z(b).total_cmp(&z(a)));
                }
                // a group of thousands (an exploded DXF's lines) lists its
                // first few hundred and the selected ones: the whole list
                // was built and sent to the page on every frame
                const ROWS: usize = 300;
                let more = items.len().saturating_sub(ROWS);
                if more > 0 {
                    let mut kept: Vec<&Element> = items[..ROWS].to_vec();
                    kept.extend(
                        items[ROWS..]
                            .iter()
                            .filter(|e| self.selection.contains(e.id))
                            .take(ROWS),
                    );
                    items = kept;
                }
                let mut rows: Vec<Value> = items.iter().map(|e| row(e, opens)).collect();
                if more > 0 {
                    rows.push(json!({
                        "id": "", "name": format!("… and {more} more"), "icon": "ellipsis",
                        "sel": false, "active": false,
                        "hint": "Too many to list: pick them in the view, or use Select › Select similar",
                    }));
                }
                // a 3D view's crop boxes say whose they are
                for (r, e) in rows.iter_mut().zip(&items) {
                    if let ElementKind::CropBox(c) = &e.kind {
                        let owner = c.view.and_then(|v| model.get(v));
                        let off = if c.enabled { "" } else { " (off)" };
                        r["name"] = json!(match owner {
                            Some(v) => format!("{} · {}{off}", e.name, v.name),
                            None => format!("{}{off}", e.name),
                        });
                    }
                }
                // levels and assemblies are managed from their groups
                let act = match class.as_str() {
                    "IfcBuildingStorey" => Some(json!([
                        {"id": "level.add", "icon": "plus", "hint": "Add a level above the top one, with its floor plan"},
                        {"id": "levels", "icon": "ellipsis", "hint": "Levels window: add, duplicate, rename, move and delete levels, and make their plans"},
                    ])),
                    "CropBox" => Some(json!([
                        {"id": "crop.add", "icon": "plus", "hint": "Add a crop box to the 3D view: it crops everything outside it"},
                    ])),
                    "IfcMaterialLayerSet" => Some(json!([
                        {"id": "asm.browser", "icon": "ellipsis", "hint": "Assemblies: edit layers, add, duplicate, delete, assign"},
                    ])),
                    "IfcFurniture" => Some(json!([
                        {"id": "catalogue", "icon": "plus", "hint": "Catalogue: furniture and fixtures to place"},
                    ])),
                    "ElementType" => Some(json!([
                        {"id": "types.browser", "icon": "ellipsis", "hint": "Types: edit, add, duplicate, delete, assign, select instances"},
                    ])),
                    _ => None,
                };
                // each group its own picture (MU29: many shared the cube)
                let title = group_title(&class);
                let icon = match class.as_str() {
                    "ElementType" => "element-types",
                    "IfcFurniture" => "sofa",
                    _ => match title.to_lowercase().as_str() {
                        t if t.contains("curtain") => "curtain-wall",
                        t if t.contains("opening") || t.contains("shaft") => "shaft",
                        t if t.contains("railing") => "railing",
                        t if t.contains("footing") => "footing",
                        t if t.contains("room") => "room",
                        t if t.contains("ceiling") => "ceiling",
                        t if t.contains("join") => "join",
                        t if t.contains("stair") => "stair",
                        t if t.contains("detail") => "callout",
                        t if t.contains("note") => "sticky-note",
                        t if t.contains("text style") => "anno-styles",
                        t if t.contains("tag") => "tag",
                        t if t.contains("template") => "sheet-template",
                        t if t.contains("planting") || t.contains("tree") => "tree",
                        t if t.contains("void") => "void",
                        _ => icon_name(Icon::of_class(&class)),
                    },
                };
                json!({
                    "key": class, "title": group_title(&class), "icon": icon,
                    "open": rank(&class) < 3, "rows": rows, "acts": act,
                })
            })
            .collect();
        out.extend(groups);
        out.push(self.profiles_group());
        out.push(self.masters_group());
        let groups = out;
        json!({
            "theme": self.theme(),
            "count": format!("{} elements", self.element_count()),
            "folded": self.shell.settings.left_folded,
            "groups": groups,
        })
    }

    pub(super) fn status_state(&self) -> Value {
        let mut s = self.plan.snap;
        let n = s.switches().iter().filter(|(_, v)| **v).count();
        let total = s.switches().len();
        let snaps = match n {
            n if n == total => "All".to_string(),
            0 => "None".to_string(),
            n => format!("{n} of {total}"),
        };
        let _ = &mut s;
        let workplane = match &self.workplane {
            Some((_, name)) => name.clone(),
            None => "Level".into(),
        };
        let mut state = json!({
            "theme": self.theme(),
            "popup": self.popup_key(),
            "message": self.status,
            // what the drawing under the pointer does, after the message
            "hint": self.plan.hint.filter(|h| *h != self.status),
            // what each mouse button does here, as Blender's status bar (MU39)
            "mouse": self.mouse_hints(),
            "controls": [
                // AutoCAD's status bar: each mode a button, with its menu
                {"kind": "toggle", "id": "view.grid", "label": "GRID", "on": self.shell.settings.plan_grid,
                 "hint": "The grid behind drawings (F7)"},
                {"kind": "toggle", "id": "snap.grid", "label": "SNAP", "on": self.plan.snap.increment,
                 "hint": "Snap mode (F9): points land on a grid of the spacing set"},
                {"kind": "menu", "key": "step", "label": "", "value": self.plan.snap.spacing_label(),
                 "hint": "The snap spacing, and distance marks while dragging"},
                {"kind": "toggle", "id": "snap.ortho", "label": "ORTHO", "on": self.plan.snap.ortho,
                 "hint": "Ortho mode (F8): from the last point only along X or Y"},
                {"kind": "toggle", "id": "snap.polar", "label": "POLAR", "on": self.plan.snap.axis,
                 "hint": "Polar tracking (F10): the angles of the increment from the last point"},
                {"kind": "menu", "key": "polar", "label": "", "value": format!("{}°", self.plan.guide_step),
                 "hint": "Polar tracking's increment angle"},
                {"kind": "toggle", "id": "snap.on", "label": "OSNAP", "on": self.plan.snap.on,
                 "hint": "Object snap (F3). Shift + right-click for one snap for the next point; hold Alt to pick free of snaps."},
                {"kind": "menu", "key": "snaps", "label": "", "value": snaps, "hint": "Which object snaps are on"},
                {"kind": "toggle", "id": "snap.otrack", "label": "OTRACK", "on": self.plan.snap.references,
                 "hint": "Object snap tracking (F11): rest on a snap point a moment to track from it"},
                {"kind": "sep"},
                {"kind": "menu", "key": "workplane", "label": "Workplane", "value": workplane, "icon": "square-dashed",
                 "hint": "Where sketches and guides drawn in 3D go"},
                {"kind": "menu", "key": "pivot", "label": "Pivot", "value": self.plan.pivot.label(), "icon": "crosshair",
                 "hint": "What rotate and scale turn about. Shift+right-click places the pivot cursor."},
                {"kind": "menu", "key": "units.menu", "label": "Units", "value": crate::app::appmenu::unit_short(self.doc.model().units().length), "icon": "units",
                 "hint": "How lengths are shown and typed. Any unit can still be typed: 3 m, 10'6\", 450 mm."},
                {"kind": "sep"},
                {"kind": "meta", "label": format!("{} elements", self.element_count())},
            ],
        });
        // right after a box took several kinds, a way to keep one of them
        if self.offers_keep_only() {
            if let Some(c) = state["controls"].as_array_mut() {
                c.insert(0, json!({"kind": "menu", "key": "keeponly", "label": "Keep only", "value": "…", "icon": "square-dashed-mouse-pointer",
                    "hint": "Keep only one kind of what the box took: the walls, the doors…"}));
            }
        }
        // right after a footing went on a host, the plan that shows it
        if self.plan.footing_placed && self.status.contains(" footing placed under ") {
            let label = if crate::memberstool::foundation_plan(self.doc.model()).is_some() {
                "Show in Foundation plan"
            } else {
                "Make a Foundation plan"
            };
            if let Some(c) = state["controls"].as_array_mut() {
                c.insert(0, json!({"kind": "button", "id": "footing.foundation", "label": label, "icon": "footing",
                    "hint": "Open the plan where footings are drawn, with the floor above as its underlay"}));
            }
        }
        // right after an export, the way to the file it wrote
        if self.last_export.as_deref() == Some(self.status.as_str()) {
            if let Some(c) = state["controls"].as_array_mut() {
                c.insert(0, json!({"kind": "button", "id": "export.folder", "label": "Open the folder", "icon": "folder-open",
                    "hint": "Show the exported file in the system's file browser"}));
            }
        }
        state
    }

    fn theme(&self) -> &'static str {
        self.shell.theme.id()
    }

    /// Switch theme everywhere and remember it for next time.
    pub(super) fn set_theme(&mut self, ctx: &egui::Context, t: Theme) {
        self.shell.theme = t;
        style(ctx, t);
        self.shell.settings.theme = t.id().into();
        self.shell.settings.store();
        self.status = format!("Theme: {}.", t.label());
    }

    fn popup_key(&self) -> Option<String> {
        self.shell.popup.as_ref().map(|p| p.key.clone())
    }

    /// While the palette is open, the keys typed in the views go to it: its
    /// page doesn't always get the keyboard when opened from a shortcut.
    pub(super) fn palette_keys(&mut self, raw: &mut egui::RawInput) {
        let Some(key) = self.popup_key() else { return };
        let Some(web) = &self.shell.web else { return };
        if key != "palette" {
            // arrows and Enter walk an open menu
            let mut keys = vec![];
            raw.events.retain(|e| match e {
                egui::Event::Key {
                    key, pressed: true, ..
                } if matches!(
                    key,
                    egui::Key::ArrowDown
                        | egui::Key::ArrowUp
                        | egui::Key::ArrowLeft
                        | egui::Key::ArrowRight
                        | egui::Key::Enter
                ) =>
                {
                    keys.push(match key {
                        egui::Key::ArrowDown => "ArrowDown",
                        egui::Key::ArrowUp => "ArrowUp",
                        egui::Key::ArrowLeft => "ArrowLeft",
                        egui::Key::ArrowRight => "ArrowRight",
                        _ => "Enter",
                    });
                    false
                }
                _ => true,
            });
            for k in keys {
                web.run(Pane::Popup, &format!("window.CB && CB.nav({})", json!(k)));
            }
            return;
        }
        let mut text = String::new();
        let mut keys = vec![];
        raw.events.retain(|e| match e {
            egui::Event::Text(t) => {
                text.push_str(t);
                false
            }
            egui::Event::Key { key, pressed, .. } => {
                if *pressed {
                    // the page's names, as a browser gives them
                    keys.push(match key {
                        egui::Key::ArrowDown => "ArrowDown",
                        egui::Key::ArrowUp => "ArrowUp",
                        k => k.name(),
                    });
                }
                false
            }
            _ => true,
        });
        if !text.is_empty() || !keys.is_empty() {
            web.run(
                Pane::Popup,
                &format!(
                    "window.CB && CB.feed({})",
                    json!({"text": text, "keys": keys})
                ),
            );
        }
    }

    /// The command palette: every action, found by typing.
    pub(super) fn open_palette(&mut self, ctx: &egui::Context) {
        let screen = ctx.viewport_rect();
        let w = 560.0f32.min(screen.width() - 32.0);
        self.shell.popup = Some(Popup {
            key: "palette".into(),
            at: egui::pos2(screen.center().x - w / 2.0, screen.top() + 90.0),
            up: None,
            above: None,
            size: egui::vec2(w, 380.0),
            lead: 0.0,
        });
        self.shell.focus_popup = true;
    }

    /// The New project window, in the middle of the window.
    pub(super) fn open_new_project(&mut self, ctx: &egui::Context) {
        if self.shell.web.is_none() {
            // the classic panels keep the File menu's list
            self.new_project_classic = true;
            return;
        }
        let screen = ctx.viewport_rect();
        let size = egui::vec2(
            900.0f32.min(screen.width() - 32.0),
            520.0f32.min(screen.height() - 32.0),
        );
        self.shell.popup = Some(Popup {
            key: "newproject".into(),
            at: screen.center() - size / 2.0,
            up: None,
            above: None,
            size,
            lead: 0.0,
        });
        self.shell.focus_popup = true;
    }

    /// The New project window's choices, for its page.
    fn new_project_state(&self) -> Value {
        let card = |s: &crate::app::appmenu::Start| json!({"id": s.id, "title": s.title, "line": s.line, "icon": s.icon});
        json!({
            "title": "New project",
            "starts": crate::app::appmenu::STARTS.iter().map(card).collect::<Vec<_>>(),
            "samples_title": "Samples to learn from · each shows one thing",
            "samples": crate::app::appmenu::SAMPLES.iter().map(card).collect::<Vec<_>>(),
            "note": "A sample opens as a new, unsaved project, so the original is never changed.",
        })
    }

    fn close_popup(&mut self) {
        // the Save the changes window goes only by its own buttons and keys
        if self.close_ask
            && self
                .shell
                .popup
                .as_ref()
                .is_some_and(|p| p.key == CLOSE_KEY)
        {
            return;
        }
        self.shell.popup = None;
        if let Some(web) = &mut self.shell.web {
            web.hide_popup();
        }
    }

    /// The Save the changes window, in the middle of the window, open
    /// while the close is asked (it takes the place of any menu).
    pub(super) fn show_close_dialog(&mut self, ctx: &egui::Context) {
        if self
            .shell
            .popup
            .as_ref()
            .is_some_and(|p| p.key == CLOSE_KEY)
        {
            return;
        }
        let screen = ctx.viewport_rect();
        // the page says how tall it is once drawn
        let size = egui::vec2(480.0, 160.0);
        self.shell.popup = Some(Popup {
            key: CLOSE_KEY.into(),
            at: screen.center() - size / 2.0,
            up: None,
            above: None,
            size,
            lead: 0.0,
        });
        self.shell.focus_popup = true;
    }

    pub(super) fn hide_close_dialog(&mut self) {
        if self
            .shell
            .popup
            .as_ref()
            .is_some_and(|p| p.key == CLOSE_KEY)
        {
            self.shell.popup = None;
            if let Some(web) = &mut self.shell.web {
                web.hide_popup();
            }
        }
    }

    fn handle_web(&mut self, ctx: &egui::Context, msg: Msg) {
        let b = &msg.body;
        let t = b["t"].as_str().unwrap_or("");
        match t {
            "ready" => {
                if msg.pane == Pane::Help {
                    self.shell.help.resend();
                }
                if let Some(web) = &mut self.shell.web {
                    web.resend(msg.pane);
                }
            }
            "down" if msg.pane != Pane::Popup => self.close_popup(),
            // a page's own measurements (diagnostics, format 4)
            "diag" => {
                if let Some(ua) = b["ua"].as_str() {
                    crate::diag::page_engine(ua);
                }
                let ms = |v: &serde_json::Value| v.as_f64().filter(|x| x.is_finite() && *x >= 0.0);
                let local: Vec<f64> = b["local"]
                    .as_array()
                    .map(|a| a.iter().filter_map(ms).collect())
                    .unwrap_or_default();
                let round: Vec<(&'static str, f64)> = b["round"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|r| {
                                let k = crate::diag::message_kind(r[0].as_str()?);
                                Some((k, ms(&r[1])?))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                crate::diag::page_samples(&local, &round);
            }
            "focus" => {
                if let Some(web) = &mut self.shell.web {
                    web.focus_views();
                }
            }
            "close" => self.close_popup(),
            // Save the changes: save, discard or cancel
            "closeask" => {
                let what = b["do"].as_str().unwrap_or("").to_string();
                self.close_do(ctx, &what);
            }
            "bar" => self.shell.bar = Some(crate::optionbar::Measure::from_json(b)),
            // a double-click in the project browser: a type opens on its
            // own, anything else in the model is framed in 3D
            "open" => {
                let want = b["id"].as_str().unwrap_or("");
                let Some(e) = self.doc.model().iter().find(|e| e.id.0.to_string() == want) else {
                    return;
                };
                match e.kind {
                    ElementKind::ElementType(_) => self.open_type_preview(e.id),
                    ElementKind::View(_) | ElementKind::Sheet(_) => {}
                    _ => {
                        self.selection.only(e.id);
                        self.frame_selection();
                    }
                }
            }
            "reorder" => {
                let id = |k: &str| {
                    let s = b[k].as_str()?;
                    self.doc
                        .model()
                        .iter()
                        .find(|e| e.id.0.to_string() == s)
                        .map(|e| e.id)
                };
                if let Some(moved) = id("id") {
                    let tx = crate::browser::reorder(self.doc.model(), moved, id("before"));
                    let r = self.doc.commit(tx);
                    let name = self
                        .doc
                        .model()
                        .get(moved)
                        .map(|e| e.name.clone())
                        .unwrap_or_default();
                    self.report(
                        r,
                        format!("Moved {name}. The group keeps your order; its sort button puts it back."),
                    );
                }
            }
            "act" => {
                let id = b["id"].as_str().unwrap_or("").to_string();
                let keep = b["keep"].as_bool().unwrap_or(false);
                if msg.pane == Pane::Popup && !keep {
                    self.close_popup();
                }
                self.run_action(ctx, &id);
            }
            "tip" => {
                // a web row's hint, drawn by the app in its theme (MU26)
                let text = b["text"].as_str().unwrap_or("").trim().to_string();
                // asked for while the pointer moves over the drawing area: a
                // bar redrawn under where it last saw the pointer
                let now = ctx.input(|i| i.time);
                let stale = now - self.pointer_seen < crate::app::TIP_PAUSE;
                self.shell.web_tip = match (&self.shell.web, text.is_empty() || stale) {
                    (Some(web), false) => {
                        let o = web.rects[msg.pane as usize].min;
                        let f = |k: &str| b[k].as_f64().unwrap_or(0.0) as f32;
                        let r = egui::Rect::from_min_size(
                            o + egui::vec2(f("x"), f("y")),
                            egui::vec2(f("w"), f("h")),
                        );
                        Some((text, r))
                    }
                    _ => None,
                };
            }
            "popup" => {
                let Some(web) = &self.shell.web else { return };
                let origin = web.rects[msg.pane as usize].min;
                let x = b["x"].as_f64().unwrap_or(0.0) as f32;
                let y = b["y"].as_f64().unwrap_or(0.0) as f32;
                let w = b["w"].as_f64().unwrap_or(0.0) as f32;
                let up = b["up"].as_f64().map(|u| origin.y + u as f32);
                let above = b["top"].as_f64().map(|u| origin.y + u as f32);
                let key = b["key"].as_str().unwrap_or("").to_string();
                // no menus over the Save the changes window
                if self.close_ask {
                    return;
                }
                let n = self.menu_items(&key).len() as f32;
                self.shell.popup = Some(Popup {
                    key,
                    at: origin + egui::vec2(x, y),
                    up,
                    above,
                    size: egui::vec2(w.max(220.0), 12.0 + 29.0 * n),
                    lead: 0.0,
                });
            }
            "size" => {
                // the New project window keeps the size it opened with
                if crate::diag::enabled() && b["d"].is_object() {
                    crate::diag::menu_event(crate::diag::MenuEvent::Asked(Box::new(menu_ask(
                        b,
                        self.shell.popup.as_ref(),
                    ))));
                }
                if let Some(p) = self.shell.popup.as_mut().filter(|p| p.key != "newproject") {
                    if crate::diag::enabled() {
                        let same = |k: &str, v: f32| {
                            b[k].as_f64().is_none_or(|x| (x as f32 - v).abs() < 0.5)
                        };
                        if same("h", p.size.y)
                            && (same("w", p.size.x)
                                || matches!(p.key.as_str(), "palette" | CLOSE_KEY))
                            && same("lx", p.lead)
                        {
                            crate::diag::count("web# size same");
                        }
                    }
                    let h = b["h"].as_f64().unwrap_or(100.0) as f32;
                    // the palette and Save the changes keep the width they
                    // were opened with
                    let w = match p.key.as_str() {
                        "palette" | CLOSE_KEY => p.size.x,
                        _ => b["w"].as_f64().unwrap_or(200.0) as f32,
                    };
                    p.size = egui::vec2(w, h);
                    p.lead = b["lx"].as_f64().unwrap_or(0.0) as f32;
                }
            }
            "set" => {
                // a length field sends what was typed, in any unit
                let v = match (b["value"].as_f64(), b["text"].as_str()) {
                    (Some(v), _) => v,
                    (None, Some(t)) => match crate::units::parse(t) {
                        Some(v) => v,
                        None => {
                            self.status = format!(
                                "Couldn't read \"{t}\" as a length. Try 3'-6 1/2\", 1067 or 1.2 m."
                            );
                            return;
                        }
                    },
                    _ => return,
                };
                self.set_tool_number(b["key"].as_str().unwrap_or(""), v);
            }
            "pick" => {
                let want = b["id"].as_str().unwrap_or("");
                // a profile of the browser's Profiles group (MU27 block 5)
                if let Some(name) = want.strip_prefix("profile:") {
                    let name = name.to_string();
                    self.profiles_action("profiles.open", &name);
                    return;
                }
                // a master of the browser's Masters group (MU40)
                if let Some(id) = want.strip_prefix("master:") {
                    let id = id.to_string();
                    self.masters_action("master.open", &id);
                    return;
                }
                let Some(e) = self.doc.model().iter().find(|e| e.id.0.to_string() == want) else {
                    return;
                };
                let (id, opens) = (
                    e.id,
                    matches!(e.kind, ElementKind::View(_) | ElementKind::Sheet(_)),
                );
                if b["add"].as_bool().unwrap_or(false) {
                    self.selection.toggle(id);
                } else {
                    self.selection.only(id);
                    if opens {
                        self.active_view = Some(id);
                    }
                }
                self.face = None;
            }
            "key" => {
                let code = b["code"].as_str().unwrap_or("");
                let name = b["key"].as_str().unwrap_or("");
                let Some(key) = egui::Key::from_name(code).or_else(|| egui::Key::from_name(name))
                else {
                    return;
                };
                let ctrl = b["ctrl"].as_bool().unwrap_or(false);
                let modifiers = egui::Modifiers {
                    alt: b["alt"].as_bool().unwrap_or(false),
                    ctrl,
                    shift: b["shift"].as_bool().unwrap_or(false),
                    mac_cmd: false,
                    command: ctrl,
                };
                for pressed in [true, false] {
                    self.shell.keys.push(egui::Event::Key {
                        key,
                        physical_key: Some(key),
                        pressed,
                        repeat: b["repeat"].as_bool().unwrap_or(false),
                        modifiers,
                    });
                }
                if !ctrl && name.chars().count() == 1 {
                    self.shell.keys.push(egui::Event::Text(name.into()));
                }
                ctx.request_repaint();
            }
            _ => {}
        }
    }

    /// Lay out the web panes round the views. Returns false when there is
    /// no web interface, and the classic panels are drawn instead.
    pub(super) fn web_panels(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) -> bool {
        if self.shell.classic || self.shell.failed.is_some() {
            WebUi::pump();
            if let Some(web) = &self.shell.web {
                for m in web.take() {
                    let _ = m;
                }
            }
            return false;
        }
        if self.shell.web.is_none() {
            match WebUi::new(frame, ui.ctx()) {
                Ok(w) => self.shell.web = Some(w),
                Err(e) => {
                    self.status = format!("Using the classic panels: {e}");
                    self.shell.failed = Some(e);
                    return false;
                }
            }
        }
        let ctx = ui.ctx().clone();
        {
            let _t = crate::diag::timed("web: pump", "web: pump cpu");
            WebUi::pump();
        }
        let msgs = self
            .shell
            .web
            .as_ref()
            .map(|w| w.take())
            .unwrap_or_default();
        {
            let _t = crate::diag::timed("web: messages", "web: messages cpu");
            for m in msgs {
                crate::diag::count(crate::diag::received(m.body["t"].as_str().unwrap_or("")));
                self.handle_web(&ctx, m);
            }
        }
        // what the app draws itself: below the bars, right of the browser,
        // above the status bar
        if let Some(web) = &self.shell.web {
            use crate::webui::Pane;
            let mut r = ctx.content_rect();
            let top = web.rects[Pane::Top as usize];
            let left = web.rects[Pane::Left as usize];
            let status = web.rects[Pane::Status as usize];
            if top.height() > 1.0 {
                r.min.y = r.min.y.max(top.bottom());
            }
            if left.width() > 1.0 {
                r.min.x = r.min.x.max(left.right());
            }
            if status.height() > 1.0 {
                r.max.y = r.max.y.min(status.top());
            }
            NATIVE.with(|n| n.set(Some(r)));
        }
        // a web row's hint, as the app's own tooltips look (MU26)
        if let Some((text, r)) = self
            .shell
            .web_tip
            .clone()
            .filter(|_| self.shell.popup.is_none())
        {
            let screen = ctx.content_rect();
            let below = r.bottom() + 6.0;
            // web panels paint over the app's own drawing, so the tip
            // keeps to the right of the browser panel (MU27: it was cut)
            let left_edge = self
                .shell
                .web
                .as_ref()
                .map(|w| w.rects[crate::webui::Pane::Left as usize])
                .filter(|l| l.width() > 1.0 && l.top() < below + 40.0 && l.bottom() > below)
                .map_or(screen.left(), |l| l.right());
            let x = r.left().min(screen.right() - 380.0).max(left_edge + 4.0);
            egui::Area::new(egui::Id::new("web-tip"))
                .order(egui::Order::Tooltip)
                .fixed_pos(egui::pos2(x, below))
                .interactable(false)
                .show(&ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_max_width(360.0);
                        ui.label(text);
                    });
                });
        }
        // a tool picked off the tab shown (by its key, a menu or the
        // palette) brings its own tab
        if self.shell.tab_tool != Some(self.plan.tool) {
            self.shell.tab_tool = Some(self.plan.tool);
            if !crate::tooltabs::holds(self.shell.settings.tools_tab, self.plan.tool) {
                self.shell.settings.tools_tab = crate::tooltabs::home_of(self.plan.tool);
            }
        }
        if self.shell.classic {
            // just switched to the classic panels
            return false;
        }
        // A click in the views or Escape closes an open menu.
        if self.shell.popup.is_some()
            && ctx.input(|i| i.pointer.any_pressed() || i.key_pressed(egui::Key::Escape))
        {
            self.close_popup();
        }

        let ppp = ctx.pixels_per_point();
        let none = egui::Frame::NONE;
        let top = egui::Panel::top("web_top")
            .exact_size(self.top_h(&ctx))
            .resizable(false)
            .show_separator_line(false)
            .frame(none)
            .show(ui, |_| ())
            .response
            .rect;
        let status = egui::Panel::bottom("web_status")
            .exact_size(STATUS_H)
            .resizable(false)
            .show_separator_line(false)
            .frame(none)
            .show(ui, |_| ())
            .response
            .rect;
        // drag the browser's right edge to widen it
        let folded = self.shell.settings.left_folded;
        let left = egui::Panel::left(if folded { "web_left_rail" } else { "web_left" })
            .default_size(if folded {
                44.0
            } else {
                self.shell.settings.left_width
            })
            .size_range(if folded { 44.0..=44.0 } else { 180.0..=520.0 })
            .resizable(!folded)
            .show_separator_line(true)
            .frame(egui::Frame::NONE.fill(ui.visuals().panel_fill))
            .show(ui, |ui| ui.allocate_space(ui.available_size()))
            .response
            .rect;
        // the page sits just inside the edge so the edge stays grabbable
        let left = left.with_max_x(left.max.x - 3.0);
        // the browser's fold handle on its right edge (MU29)
        if crate::app::fold_handle(
            &ctx,
            "browser",
            egui::pos2(left.right() + 3.0, left.center().y - 23.0),
            folded,
            false,
            if folded {
                "Open the project browser (Ctrl+[)"
            } else {
                "Fold the browser to a rail (Ctrl+[)"
            },
        ) {
            self.shell.settings.left_folded = !folded;
            self.shell.settings.store();
        }
        let width = (left.width() + 3.0).round();
        if !folded
            && (width - self.shell.settings.left_width).abs() >= 1.0
            && !ctx.input(|i| i.pointer.any_down())
        {
            self.shell.settings.left_width = width;
            self.shell.settings.store();
        }
        // the guide, at the right of everything while it is open; drag
        // its left edge to widen it
        let help = self.shell.help.open.then(|| {
            let r = egui::Panel::right("web_help")
                .default_size(self.shell.settings.help_width)
                .size_range(300.0..=760.0)
                .resizable(true)
                .show_separator_line(true)
                .frame(egui::Frame::NONE.fill(ui.visuals().panel_fill))
                .show(ui, |ui| ui.allocate_space(ui.available_size()))
                .response
                .rect;
            let width = r.width().round();
            if (width - self.shell.settings.help_width).abs() >= 1.0
                && !ctx.input(|i| i.pointer.any_down())
            {
                self.shell.settings.help_width = width;
                self.shell.settings.store();
            }
            r.with_min_x(r.min.x + 3.0)
        });
        let help_state = help.and_then(|_| self.help_state());

        // the 3D view's buttons, over its top-right corner (where it was
        // drawn last frame)
        let nav = self
            .rect_3d
            // docked, the 3D area's header has these
            .filter(|_| self.placement != PlanPlacement::Docked)
            .filter(|r| r.width() > 320.0 && r.height() > 120.0)
            .map(|r| {
                // as wide as it needs, or as the view when that is narrower
                let w = NAV_W.min(r.width() - 16.0);
                // the overlaid 2D view takes the top-right corner
                let x = if self.placement == PlanPlacement::Overlay {
                    r.left() + 36.0
                } else {
                    r.right() - w - 8.0
                };
                egui::Rect::from_min_size(egui::pos2(x, r.top() + 8.0), egui::vec2(w, NAV_H))
            })
            // a web pane draws over everything egui draws, so the buttons
            // step aside while a window (Types, Assemblies, materials, a
            // type's preview) lies over them
            .filter(|n| {
                !ctx.memory(|m| {
                    m.areas().visible_layer_ids().into_iter().any(|l| {
                        l.order == egui::Order::Middle
                            && m.area_rect(l.id).is_some_and(|a| a.intersects(*n))
                    })
                })
            });
        let [top_state, left_state, status_state, nav_state] = self.pane_states(&ctx);
        let states = [
            (Pane::Top, top, top_state),
            (Pane::Left, left, left_state),
            (Pane::Status, status, status_state),
        ];
        // web menus float over the whole window, the web bands included
        let screen = ctx.viewport_rect();
        let built = crate::diag::timed("web: menu build", "web: menu build cpu");
        if let Some(p) = &self.shell.popup {
            crate::diag::count(crate::diag::popup_kind(&p.key));
        }
        if self.shell.web_tip.is_some() && self.shell.popup.is_none() {
            crate::diag::count("web# tip");
        }
        let popup = self.shell.popup.as_ref().map(|p| {
            let up = p.up.or_else(|| opens_up(p, screen));
            let size = popup_size(&Popup { up, ..p.clone() }, screen);
            let mut at = p.at - egui::vec2(p.lead, 0.0);
            if let Some(bottom) = up {
                at.y = bottom - size.y;
            }
            at.x =
                at.x.min(screen.right() - size.x - 4.0)
                    .max(screen.left() + 4.0);
            at.y =
                at.y.min(screen.bottom() - size.y - 4.0)
                    .max(screen.top() + 4.0);
            let rect = egui::Rect::from_min_size(at, size);
            match p.key.as_str() {
                // the strip's controls that don't fit it
                "more" => {
                    let (head, tool, view, _) = self.option_strip(&ctx);
                    let rows = crate::optionbar::more_rows(
                        &tool,
                        &view,
                        head["label"].as_str().unwrap_or(""),
                    );
                    let empty = rows.is_empty();
                    let state = json!({"theme": self.theme(), "key": p.key, "items": [], "controls": rows});
                    return (rect, state, empty);
                }
                // the New project window keeps its own size, but never
                // more than the window has now: one made smaller after it
                // opened still shows the buttons (issue 24)
                "newproject" => {
                    let room = (screen.size() - egui::vec2(32.0, 32.0)).max(egui::vec2(240.0, 200.0));
                    let rect = egui::Rect::from_center_size(screen.center(), p.size.min(room));
                    let state = json!({"theme": self.theme(), "key": p.key, "items": [], "dialog": self.new_project_state()});
                    return (rect, state, false);
                }
                // Save the changes: in the middle, as tall as its page asks,
                // never more than the window (it scrolls then)
                CLOSE_KEY => {
                    let room = (screen.size() - egui::vec2(32.0, 32.0)).max(egui::vec2(240.0, 120.0));
                    let rect = egui::Rect::from_center_size(screen.center(), p.size.min(room));
                    let state = json!({"theme": self.theme(), "key": p.key, "items": [], "close": self.close_state_json()});
                    return (rect, state, false);
                }
                // a few lines on the tool in use
                "toolhelp" => {
                    // never over a view's own toolbar or over Properties:
                    // under the 3D view's buttons when it would cover them
                    let mut rect = rect;
                    if let Some(n) = nav.filter(|n| n.intersects(rect)) {
                        rect = rect.translate(egui::vec2(0.0, n.bottom() + 6.0 - rect.top()));
                    }
                    let right = [self.rect_2d, self.rect_3d]
                        .into_iter()
                        .flatten()
                        .map(|r| r.right())
                        .fold(f32::NEG_INFINITY, f32::max);
                    if right.is_finite() && rect.right() > right - 4.0 {
                        rect = rect.translate(egui::vec2(right - 4.0 - rect.right(), 0.0));
                    }
                    let help = self.tool_quick_help();
                    let state = json!({"theme": self.theme(), "key": p.key, "items": [], "help": help});
                    return (rect, state, false);
                }
                _ => {}
            }
            let items = self.menu_items(&p.key);
            // the Create menu lists every tool: its sections side by side
            let columns = match p.key.as_str() {
                "menu:Create" => 3,
                "menu:Disegna" => 2,
                "menu:Modifica" => 2,
                _ => 1,
            };
            (
                rect,
                json!({"theme": self.theme(), "key": p.key, "items": ui_model::list(&items), "columns": columns,
                    "up": up.is_some(),
                    // the room round where the menu opened, for its submenus
                    "room": {
                        "r": screen.right() - 6.0 - p.at.x,
                        "l": p.at.x - screen.left() - 6.0,
                        "d": screen.bottom() - 6.0 - p.at.y,
                        "u": up.map_or(0.0, |b| b - screen.top() - 6.0),
                    }}),
                items.is_empty(),
            )
        });
        let icons_extra = self.profile_thumbs();
        drop(built);
        let Some(web) = &mut self.shell.web else {
            return false;
        };
        web.tell_diagnostics();
        for (pane, rect, state) in states {
            web.place(pane, rect, ppp);
            web.send_state(pane, &state);
        }
        match nav {
            Some(rect) => {
                web.place(Pane::Nav, rect, ppp);
                web.send_state(Pane::Nav, &nav_state);
            }
            None => web.park(Pane::Nav),
        }
        match help {
            Some(rect) => {
                web.place(Pane::Help, rect, ppp);
                if let Some(state) = help_state {
                    web.send(Pane::Help, &state);
                }
            }
            None => web.park(Pane::Help),
        }
        match popup {
            Some((_, _, true)) => self.close_popup(),
            Some((rect, state, false)) => {
                let mut state = state;
                state["icons"] = serde_json::Value::Object(icons_extra);
                web.send(Pane::Popup, &state);
                web.show_popup(rect, ppp);
                if std::mem::take(&mut self.shell.focus_popup) {
                    web.focus(Pane::Popup);
                }
            }
            None => web.hide_popup(),
        }
        // Pages wake the app when they send a message (see WebUi::new). On
        // Linux they live on GTK, which only runs while frames pump it.
        #[cfg(target_os = "linux")]
        ctx.request_repaint_after(std::time::Duration::from_millis(30));
        true
    }

    /// Open the menu `key` under `r` (a button drawn by egui), or close it
    /// when it is open already.
    pub(super) fn toggle_popup(&mut self, key: &str, r: egui::Rect) {
        if self.shell.web.is_none() {
            return;
        }
        if self.shell.popup.as_ref().is_some_and(|p| p.key == key) {
            self.shell.popup = None;
            return;
        }
        let n = self.menu_items(key).len() as f32;
        // a menu that would run off the views' right edge ends under its button
        let right = self
            .areas
            .rects
            .iter()
            .map(|a| a.right())
            .fold(r.right(), f32::max);
        let x = if r.left() + 240.0 > right {
            r.right() - 240.0
        } else {
            r.left()
        };
        self.shell.popup = Some(Popup {
            key: key.into(),
            at: egui::pos2(x, r.bottom() + 4.0),
            up: None,
            above: Some(r.top() - 4.0),
            size: egui::vec2(240.0, 12.0 + 29.0 * n),
            lead: 0.0,
        });
    }

    /// Open the right-click menu a view asked for this frame.
    pub(super) fn open_view_menu(&mut self) {
        if let (Some(pos), true) = (
            self.plan.osnap_menu_request.take(),
            self.shell.web.is_some(),
        ) {
            let n = self.menu_items("osnapmenu").len() as f32;
            self.shell.popup = Some(Popup {
                key: "osnapmenu".into(),
                at: pos + egui::vec2(2.0, 2.0),
                up: None,
                above: Some(pos.y - 2.0),
                size: egui::vec2(230.0, 12.0 + 28.0 * n),
                lead: 0.0,
            });
            return;
        }
        let Some(pos) = self.plan.menu_request.take() else {
            return;
        };
        if self.shell.web.is_none() {
            return;
        }
        let n = self.menu_items("context").len() as f32;
        self.shell.context_3d = self.shell.menu_3d;
        self.shell.popup = Some(Popup {
            key: "context".into(),
            at: pos + egui::vec2(2.0, 2.0),
            up: None,
            above: Some(pos.y - 2.0),
            size: egui::vec2(230.0, 12.0 + 28.0 * n),
            lead: 0.0,
        });
    }

    /// The classic egui menu bar, drawn from the same items as the web one.
    pub(super) fn classic_menu(&mut self, ui: &mut egui::Ui) {
        let mut picked = None;
        egui::MenuBar::new().ui(ui, |ui| {
            for m in ["File", "Edit", "View", "Materials", "Window", "Help"] {
                let items = self.menu_items(&format!("menu:{m}"));
                ui.menu_button(m, |ui| {
                    if let Some(id) = ui_model::show(ui, &items) {
                        picked = Some(id);
                    }
                });
            }
            ui.separator();
            ui.label("File:");
            ui.add(
                egui::TextEdit::singleline(&mut self.path)
                    .vertical_align(egui::Align::Center)
                    .desired_width(220.0),
            );
        });
        if let Some(id) = picked {
            let ctx = ui.ctx().clone();
            self.run_action(&ctx, &id);
        }
    }
}

/// How big a popup is shown: as its page asks, but never past the window.
/// A menu opening down keeps to the room below where it opens (or the
/// whole window height when that is too little); the page scrolls the rest.
/// Where the bottom of a menu goes that has no room below its button but
/// more above it: it opens upwards from the button's top.
/// A size a popup's page asked for, with the details it sent (`d`, only
/// while diagnostics are on) and the popup's size in the app then
/// (format 5). Whatever is missing or not a number stays empty.
fn menu_ask(b: &Value, popup: Option<&Popup>) -> crate::diag::MenuAsk {
    let d = &b["d"];
    let num = |v: &Value| v.as_f64().filter(|x| x.is_finite());
    let nums = |v: &Value| -> Vec<f64> {
        v.as_array()
            .map(|a| a.iter().map(|x| num(x).unwrap_or(f64::NAN)).collect())
            .unwrap_or_default()
    };
    let pairs = |v: &Value| -> Vec<[f64; 2]> {
        v.as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|p| Some([num(&p[0])?, num(&p[1])?]))
                    .collect()
            })
            .unwrap_or_default()
    };
    let win = nums(&d["win"]);
    let at = |i: usize| win.get(i).copied().unwrap_or(f64::NAN);
    crate::diag::MenuAsk {
        id: d["id"].as_str().unwrap_or("").chars().take(120).collect(),
        why: d["why"]
            .as_str()
            .unwrap_or("altro")
            .chars()
            .take(20)
            .collect(),
        at: num(&d["at"]).unwrap_or(f64::NAN),
        prev: [num(&d["prev"][0]), num(&d["prev"][1]), num(&d["prev"][2])],
        asked: [
            num(&b["w"]).unwrap_or(f64::NAN),
            num(&b["h"]).unwrap_or(f64::NAN),
            num(&b["lx"]).unwrap_or(0.0),
        ],
        raw: num(&d["raw"][0])
            .zip(num(&d["raw"][1]))
            .map(|(w, h)| [w, h]),
        nat: pairs(&d["nat"]),
        boxes: d["boxes"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|p| Some([num(&p[0])?, num(&p[1])?, num(&p[2])?, num(&p[3])?]))
                    .collect()
            })
            .unwrap_or_default(),
        scroll: d["scroll"]
            .as_array()
            .map(|a| a.iter().map(|x| x.as_bool().unwrap_or(false)).collect())
            .unwrap_or_default(),
        win: [at(0), at(1), at(2), at(3)],
        dpr: num(&d["dpr"]).unwrap_or(f64::NAN),
        had: popup.map_or([f32::NAN; 3], |p| [p.size.x, p.size.y, p.lead]),
    }
}

fn opens_up(p: &Popup, screen: egui::Rect) -> Option<f32> {
    let top = p.above?;
    let below = screen.bottom() - p.at.y - 6.0;
    let above = top - screen.top() - 6.0;
    (below < p.size.y && above > below).then_some(top)
}

/// The popup key of the Save the changes window.
const CLOSE_KEY: &str = "closeask";

fn popup_size(p: &Popup, screen: egui::Rect) -> egui::Vec2 {
    let margin = 6.0;
    let room = match p.up {
        Some(bottom) => bottom - screen.top() - margin,
        None => screen.bottom() - p.at.y - margin,
    };
    let room = if room < 240.0 {
        screen.height() - 2.0 * margin
    } else {
        room
    };
    egui::vec2(
        p.size.x.min(screen.width() - 2.0 * margin),
        p.size.y.min(room).max(40.0),
    )
}

/// Where a new project or a sample would be saved: beside the projects
/// opened before, never over one of them.
fn new_path(name: &str) -> String {
    format!("{name}.creabim")
}

/// egui's spacing and type, roomier than its defaults.
pub(super) fn style(ctx: &egui::Context, theme: Theme) {
    let p = theme.palette();
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("theme.palette"), p));
    let mode = if p.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(mode);
    ctx.set_visuals_of(mode, visuals(theme));
    ctx.all_styles_mut(|s| {
        use egui::{FontId, TextStyle};
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(8.0, 3.0);
        s.spacing.interact_size.y = 24.0;
        // a slider's track thick enough to read as one
        s.spacing.slider_rail_height = 6.0;
        // soft corners on every menu, list and popup, as the web menus
        // have (MU35: the app's own were square)
        s.visuals.menu_corner_radius = egui::CornerRadius::same(10);
        s.visuals.window_corner_radius = egui::CornerRadius::same(10);
        s.spacing.menu_margin = egui::Margin::same(6);
        // thin floating scroll bars, like the web panels' (MU18)
        let mut scroll = egui::style::ScrollStyle::thin();
        scroll.foreground_color = false;
        s.spacing.scroll = scroll;
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(13.0));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(13.0));
        s.text_styles
            .insert(TextStyle::Heading, FontId::proportional(16.0));
    });
}

/// `a` moved `t` of the way to `b`.
fn mix(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    egui::Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// egui's look, matched to the web interface so the properties panel and
/// the views' own controls sit with it. Every control has a fill and an
/// outline that stand out from the window it is in, so a button reads as
/// a button, a dropdown as a field with its arrow, a text box as a box and
/// a slider as a track; hovering strengthens both.
pub(super) fn visuals(theme: Theme) -> egui::Visuals {
    use egui::{CornerRadius, Stroke};
    let p = theme.palette();
    let mut v = if p.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = p.panel;
    v.window_fill = p.panel2;
    v.faint_bg_color = p.panel2;
    v.extreme_bg_color = p.field;
    v.text_edit_bg_color = Some(p.field);
    v.slider_trailing_fill = true;
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(8);
    // also the filled part of a slider's track
    v.selection.bg_fill = p.accent.gamma_multiply(if p.dark { 0.45 } else { 0.4 });
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.hyperlink_color = p.accent;
    // a steady caret in the accent colour (MU27: the app repaints only on
    // input, so a blinking one was often caught off and seemed missing)
    v.text_cursor.stroke = Stroke::new(2.0, p.accent);
    v.text_cursor.blink = false;
    v.weak_text_color = Some(p.muted);
    v.override_text_color = None;
    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    w.noninteractive.fg_stroke.color = p.text;
    w.noninteractive.bg_fill = p.panel;
    w.inactive.fg_stroke.color = p.text;
    // buttons, dropdowns and slider tracks are filled a step off the
    // window; text fields stay light (dark in the dark themes), so the two
    // read apart
    let control = if p.dark {
        p.raise
    } else {
        mix(p.panel, p.raise2, 0.7)
    };
    let hover = if p.dark {
        p.raise2
    } else {
        mix(p.raise2, p.edge, 0.6)
    };
    for (state, fill, edge) in [
        (&mut w.inactive, control, p.edge),
        (&mut w.hovered, hover, p.muted),
        (&mut w.active, hover, p.accent),
        (&mut w.open, control, p.accent),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.corner_radius = CornerRadius::same(6);
        state.bg_stroke = Stroke::new(1.0, edge);
    }
    w.noninteractive.corner_radius = CornerRadius::same(6);
    v
}

/// The Align tool, in the Edit and right-click menus.
fn align_item() -> Item {
    Item::new("align", "Align to a reference…")
        .icon("align-tool")
        .hint("Pick a reference line (a wall face, an edge, a guide or a grid line), then an edge to bring flush with it")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key as a page forwards it: pressed and let go in one frame, with
    /// its modifiers on the key only.
    fn forwarded(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
        [true, false]
            .map(|pressed| egui::Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers,
            })
            .to_vec()
    }

    #[test]
    fn ctrl_s_typed_in_a_page_saves_and_does_not_scale() {
        let ctx = egui::Context::default();
        let mut shell = Shell {
            keys: forwarded(egui::Key::S, egui::Modifiers::COMMAND),
            ..Default::default()
        };
        let mut raw = egui::RawInput::default();
        assert!(shell.feed_keys(&mut raw), "a next frame lets go of Ctrl");
        let mut seen = (false, None);
        ctx.run_ui(raw, |ui| {
            seen = (
                ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)),
                crate::planview::start_keys(ui.ctx()),
            );
        })
        .textures_delta
        .clear();
        assert!(seen.0, "Ctrl+S reads as Save");
        assert_eq!(seen.1, None, "and starts no Scale");

        // the next frame Ctrl is up again, so S alone scales
        let mut raw = egui::RawInput::default();
        assert!(!shell.feed_keys(&mut raw));
        ctx.run_ui(raw, |ui| {
            assert!(!ui.input(|i| i.modifiers.command));
        })
        .textures_delta
        .clear();
        shell.keys = forwarded(egui::Key::S, egui::Modifiers::NONE);
        let mut raw = egui::RawInput::default();
        shell.feed_keys(&mut raw);
        let mut scale = None;
        ctx.run_ui(raw, |ui| scale = crate::planview::start_keys(ui.ctx()))
            .textures_delta
            .clear();
        assert_eq!(scale, Some((crate::modal::Mode::Scale, false)));
    }

    /// Every row's mark, by id, as the left column shows it.
    fn row_marks(left: &Value) -> std::collections::HashMap<String, Value> {
        left["groups"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|g| g["rows"].as_array().unwrap())
            .map(|r| (r["id"].as_str().unwrap().to_string(), r["mark"].clone()))
            .collect()
    }

    /// W-1: the left column is built again only when what it shows can
    /// have changed, and is then always what building it from scratch
    /// gives (`left_state` checks that itself in tests, on every call):
    /// moves of drafting lines, walls and slabs leave it; a mark numbered
    /// by place that a move changes, a name, a level's height, a door
    /// made a window, an element in or out, undo, redo, the selection,
    /// the active view and another project each build it again.
    #[test]
    fn the_left_column_is_built_again_exactly_when_what_it_shows_changes() {
        use creabim_core::{
            marks::{MarkClass, MarkOrder, MarkRules},
            DetailItem, DetailKind, DraftShape, OpeningKind, Transaction,
        };
        let mut app = crate::app::test_app();
        let built = || LEFT_BUILT.with(|b| b.get());
        // what changed it: (step, built again?)
        let mut seen: Vec<(&str, bool)> = vec![];
        let mut look = |app: &CreaBimApp, step: &'static str| {
            let n = built();
            let left = app.left_state();
            assert_eq!(app.left_state(), left, "{step}: asked again, the same");
            seen.push((step, built() > n));
            left
        };
        look(&app, "start");
        look(&app, "nothing changed");
        let m = app.doc.model().clone();
        let walls: Vec<_> = m
            .iter()
            .filter(|e| matches!(e.kind, ElementKind::Wall(_)))
            .cloned()
            .collect();
        let plan = crate::app::diagui::first_plan(&m).expect("a plan");
        let line = Element::new(
            "Line",
            ElementKind::Detail(DetailItem::new(
                plan,
                DetailKind::draft(DraftShape::Line),
                vec![DVec2::ZERO, DVec2::new(1.0, 0.0)],
            )),
        );
        app.doc
            .commit(Transaction::new("Line").insert(line.clone()))
            .unwrap();
        look(&app, "a line added");
        let shift = |e: &Element, d: DVec2| {
            let mut e = e.clone();
            match &mut e.kind {
                ElementKind::Wall(w) => {
                    w.start += d;
                    w.end += d;
                }
                ElementKind::Detail(x) => x.points.iter_mut().for_each(|p| *p += d),
                _ => unreachable!(),
            }
            e
        };
        let now = |app: &CreaBimApp, id| app.doc.model().get(id).unwrap().clone();
        let l = now(&app, line.id);
        app.doc
            .commit(Transaction::new("Move").replace(l.clone(), shift(&l, DVec2::new(3.0, 1.0))))
            .unwrap();
        look(&app, "the line moved");
        let w = now(&app, walls[0].id);
        app.doc
            .commit(Transaction::new("Move").replace(w.clone(), shift(&w, DVec2::new(0.5, 0.0))))
            .unwrap();
        look(&app, "a wall moved, marks by model order");
        // walls numbered clockwise: a wall moved across the plan takes
        // another number
        let mut rules = MarkRules::default();
        for r in &mut rules.rules {
            if r.class == MarkClass::Wall {
                r.auto = true;
                r.order = MarkOrder::Clockwise;
            }
        }
        let tx = creabim_core::marks::set_rules(app.doc.model(), rules);
        app.doc.commit(tx).unwrap();
        let before = row_marks(&look(&app, "walls numbered clockwise"));
        let w = now(&app, walls[0].id);
        let far = DVec2::new(-60.0, -60.0);
        app.doc
            .commit(Transaction::new("Move").replace(w.clone(), shift(&w, far)))
            .unwrap();
        let after = row_marks(&look(&app, "a wall moved, marks clockwise"));
        assert_ne!(before, after, "the move renumbered the walls");
        let w = now(&app, walls[1].id);
        let mut renamed = w.clone();
        renamed.name.push_str(" (renamed)");
        app.doc
            .commit(Transaction::new("Rename").replace(w, renamed))
            .unwrap();
        look(&app, "a wall renamed");
        let (lid, _) = app
            .doc
            .model()
            .levels()
            .next()
            .map(|(e, l)| (e.id, l.clone()))
            .unwrap();
        let mut lv = now(&app, lid);
        if let ElementKind::Level(l) = &mut lv.kind {
            l.elevation += 0.25;
        }
        app.doc
            .commit(Transaction::new("Level").replace(now(&app, lid), lv))
            .unwrap();
        look(&app, "a level raised");
        let door = app
            .doc
            .model()
            .iter()
            .find(|e| matches!(&e.kind, ElementKind::Opening(o) if o.kind == OpeningKind::Door))
            .unwrap()
            .clone();
        let mut window = door.clone();
        if let ElementKind::Opening(o) = &mut window.kind {
            o.kind = OpeningKind::Window;
        }
        app.doc
            .commit(Transaction::new("Window").replace(door, window))
            .unwrap();
        look(&app, "a door made a window");
        app.doc
            .commit(Transaction::new("Delete").remove_cascade(app.doc.model(), line.id))
            .unwrap();
        look(&app, "the line deleted");
        assert!(app.doc.undo());
        look(&app, "undo");
        assert!(app.doc.redo());
        look(&app, "redo");
        app.selection.extend([walls[2].id], false);
        look(&app, "a wall selected");
        let other = app
            .doc
            .model()
            .iter()
            .find(|e| matches!(e.kind, ElementKind::View(_)) && Some(e.id) != app.active_view)
            .map(|e| e.id);
        app.active_view = other;
        look(&app, "a view opened");
        app.load_model(app.doc.model().clone());
        look(&app, "the same project opened again");
        // two projects just read, both never changed (revisions 0)
        let read = |m: creabim_core::Model| {
            serde_json::from_str::<creabim_core::Model>(&m.to_json()).unwrap()
        };
        let a = read(creabim_core::sample::sample_house());
        let b = read(creabim_core::sample::furnished_house());
        assert_eq!((a.listing_revision(), b.listing_revision()), (0, 0));
        app.active_view = None;
        app.selection.clear();
        app.doc = creabim_core::Document::from_model(a);
        look(&app, "a project read");
        app.doc = creabim_core::Document::from_model(b);
        look(&app, "another project read");
        app.shell.settings.left_folded = !app.shell.settings.left_folded;
        look(&app, "the column folded");
        let theme = app.shell.theme;
        app.shell.theme = crate::theme::Theme::ALL
            .into_iter()
            .find(|t| *t != theme)
            .unwrap();
        look(&app, "another theme");
        app.profiles.current = Some("Another profile".into());
        look(&app, "another profile");
        look(&app, "nothing changed again");
        let want = [
            ("start", true),
            ("nothing changed", false),
            ("a line added", true),
            ("the line moved", false),
            ("a wall moved, marks by model order", false),
            ("walls numbered clockwise", true),
            ("a wall moved, marks clockwise", true),
            ("a wall renamed", true),
            ("a level raised", true),
            ("a door made a window", true),
            ("the line deleted", true),
            ("undo", true),
            ("redo", true),
            ("a wall selected", true),
            ("a view opened", true),
            ("the same project opened again", true),
            ("a project read", true),
            ("another project read", true),
            ("the column folded", true),
            ("another theme", true),
            ("another profile", true),
            ("nothing changed again", false),
        ];
        assert_eq!(seen, want);
    }

    /// W-2: the left pane is sent its tree only when it changed: frames
    /// with nothing new, or only lines moved, send nothing; a rename and a
    /// selection send the new tree, exactly as built from scratch.
    #[test]
    fn the_left_pane_is_sent_only_what_changed() {
        use creabim_core::Transaction;
        let mut app = crate::app::test_app();
        let ctx = egui::Context::default();
        let mut sent = crate::webui::Sent::default();
        let mut frame = |app: &CreaBimApp| {
            let [_, left, _, _] = app.pane_states(&ctx);
            sent.update(Pane::Left, &left).map(|t| t.to_string())
        };
        let fresh = |app: &CreaBimApp| app.left_state().to_string();
        assert_eq!(frame(&app), Some(fresh(&app)), "the first frame");
        assert_eq!(frame(&app), None, "nothing new");
        let wall = app
            .doc
            .model()
            .iter()
            .find(|e| matches!(e.kind, ElementKind::Wall(_)))
            .unwrap()
            .clone();
        let mut moved = wall.clone();
        if let ElementKind::Wall(w) = &mut moved.kind {
            w.start.x += 0.3;
            w.end.x += 0.3;
        }
        app.doc
            .commit(Transaction::new("Move").replace(wall, moved.clone()))
            .unwrap();
        assert_eq!(frame(&app), None, "a wall moved: the tree is the same");
        let mut renamed = moved.clone();
        renamed.name = "Renamed wall".into();
        app.doc
            .commit(Transaction::new("Rename").replace(moved, renamed.clone()))
            .unwrap();
        let text = frame(&app).expect("renamed: sent");
        assert!(text.contains("Renamed wall"));
        assert_eq!(text, fresh(&app));
        assert_eq!(frame(&app), None, "and once");
        app.selection.extend([renamed.id], false);
        assert_eq!(frame(&app), Some(fresh(&app)), "selected: sent");
        assert!(app.doc.undo());
        assert_eq!(frame(&app), Some(fresh(&app)), "undone: sent");
        assert!(!fresh(&app).contains("Renamed wall"));
        // walls numbered clockwise: a wall moved across the plan changes
        // only marks, and they are sent
        let mut rules = creabim_core::marks::MarkRules::default();
        for r in &mut rules.rules {
            if r.class == creabim_core::marks::MarkClass::Wall {
                r.auto = true;
                r.order = creabim_core::marks::MarkOrder::Clockwise;
            }
        }
        let tx = creabim_core::marks::set_rules(app.doc.model(), rules);
        app.doc.commit(tx).unwrap();
        assert_eq!(frame(&app), Some(fresh(&app)), "numbered: sent");
        let w = app.doc.model().get(renamed.id).unwrap().clone();
        let mut far = w.clone();
        if let ElementKind::Wall(x) = &mut far.kind {
            x.start += DVec2::new(-60.0, -60.0);
            x.end += DVec2::new(-60.0, -60.0);
        }
        let listed = app.doc.model().listing_revision();
        app.doc
            .commit(Transaction::new("Move").replace(w, far))
            .unwrap();
        assert_eq!(app.doc.model().listing_revision(), listed, "only moved");
        assert_eq!(
            frame(&app),
            Some(fresh(&app)),
            "renumbered by the move: sent"
        );
    }

    /// Format 4: a page's own measurements reach the frame that receives
    /// them (malformed ones are dropped), and a size a page asks for that
    /// the popup has already is counted; the popup itself takes the size
    /// as before.
    #[test]
    fn page_measurements_and_repeated_sizes_are_recorded() {
        let _one = crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = crate::app::test_app();
        let ctx = egui::Context::default();
        app.shell.popup = Some(Popup {
            key: "menu:File".into(),
            at: egui::pos2(10.0, 10.0),
            up: None,
            above: None,
            size: egui::vec2(200.0, 300.0),
            lead: 0.0,
        });
        let msg = |body: Value| crate::webui::Msg {
            pane: Pane::Popup,
            body,
        };
        crate::diag::set_enabled(true);
        crate::diag::frame_begin(0, false, false, None);
        app.handle_web(
            &ctx,
            msg(json!({"t": "diag", "local": [4.5, -1, "x", 9.0], "round": [["size", 31.0], ["act", "bad"], [7, 2.0]]})),
        );
        app.handle_web(&ctx, msg(json!({"t": "diag", "local": "nonsense"})));
        app.handle_web(
            &ctx,
            msg(json!({"t": "size", "w": 200.0, "h": 300.0, "lx": 0.0})),
        );
        app.handle_web(
            &ctx,
            msg(json!({"t": "size", "w": 220.0, "h": 300.0, "lx": 0.0})),
        );
        crate::diag::frame_end(false, false, Default::default());
        let f = crate::diag::recent(60.0).pop().unwrap();
        crate::diag::set_enabled(false);
        assert_eq!(f.page_local, vec![4.5, 9.0]);
        assert_eq!(f.page_round, vec![("size", 31.0)]);
        let w = crate::diag::web_summary(&[f]);
        assert_eq!(
            w.count("web# size same"),
            1,
            "the first asked for what it had"
        );
        assert_eq!(
            app.shell.popup.as_ref().map(|p| p.size),
            Some(egui::vec2(220.0, 300.0)),
            "the popup takes the size asked for, as before"
        );
    }

    /// Format 5: a size asked for with its details is recorded with them
    /// and with the popup's size in the app; details missing or not
    /// numbers stay empty; the popup takes the size as before.
    #[test]
    fn a_menu_size_asked_for_is_recorded_with_its_details() {
        let _one = crate::diag::ONE.lock().unwrap_or_else(|e| e.into_inner());
        let mut app = crate::app::test_app();
        let ctx = egui::Context::default();
        app.shell.popup = Some(Popup {
            key: "menu:View".into(),
            at: egui::pos2(10.0, 10.0),
            up: None,
            above: None,
            size: egui::vec2(400.0, 694.0),
            lead: 0.0,
        });
        let msg = |body: Value| crate::webui::Msg {
            pane: Pane::Popup,
            body,
        };
        crate::diag::set_enabled(true);
        crate::diag::frame_begin(0, false, false, None);
        app.handle_web(
            &ctx,
            msg(
                json!({"t": "size", "w": 401.0, "h": 695.0, "lx": 0.0, "ly": 0.0, "d": {
                "id": "menu:View > Render", "why": "resize", "at": 1234.5,
                "prev": [400.0, 694.0, 0.0], "raw": [400.6, 694.6],
                "nat": [[232.0, 693.0], [168.0, 300.0]],
                "boxes": [[0, 0, 234, 695], [231, 380, 170, 302]],
                "scroll": [false, true],
                "win": [400.6667, 694.6667, 400, 694], "dpr": 1.5}}),
            ),
        );
        app.handle_web(
            &ctx,
            msg(json!({"t": "size", "w": 402.0, "h": 696.0, "d": {"id": 7, "win": ["x"], "nat": [[1]]}})),
        );
        // without details (diagnostics off in the page): nothing recorded
        app.handle_web(&ctx, msg(json!({"t": "size", "w": 403.0, "h": 697.0})));
        app.handle_web(
            &ctx,
            msg(json!({"t": "diag", "ua": "Mozilla/5.0 AppleWebKit/605.1.15 Version/18.0"})),
        );
        crate::diag::frame_end(false, false, Default::default());
        let f = crate::diag::recent(60.0).pop().unwrap();
        let engine = crate::diag::engine();
        crate::diag::set_enabled(false);
        let asks: Vec<&crate::diag::MenuAsk> = f
            .menu
            .iter()
            .filter_map(|e| match e {
                crate::diag::MenuEvent::Asked(a) => Some(&**a),
                _ => None,
            })
            .collect();
        assert_eq!(asks.len(), 2);
        let a = asks[0];
        assert_eq!(a.id, "menu:View > Render");
        assert_eq!(a.why, "resize");
        assert_eq!(a.prev, [Some(400.0), Some(694.0), Some(0.0)]);
        assert_eq!(a.asked, [401.0, 695.0, 0.0]);
        assert_eq!(a.raw, Some([400.6, 694.6]));
        assert_eq!(a.nat, vec![[232.0, 693.0], [168.0, 300.0]]);
        assert_eq!(a.boxes[1], [231.0, 380.0, 170.0, 302.0]);
        assert_eq!(a.scroll, vec![false, true]);
        assert_eq!(a.win[0], 400.6667);
        assert_eq!(a.dpr, 1.5);
        assert_eq!(a.had, [400.0, 694.0, 0.0]);
        let b = asks[1];
        assert_eq!((b.id.as_str(), b.why.as_str()), ("", "altro"));
        assert!(b.nat.is_empty() && b.win[0].is_nan() && b.prev == [None, None, None]);
        assert_eq!(
            b.had,
            [401.0, 695.0, 0.0],
            "after the first, as the app took it"
        );
        assert_eq!(engine.as_deref(), Some("AppleWebKit/605.1.15 Version/18.0"));
        assert_eq!(
            app.shell.popup.as_ref().map(|p| p.size),
            Some(egui::vec2(403.0, 697.0)),
            "the popup takes each size as before"
        );
    }

    /// W-1: every row's mark is the element's own, objects their type's.
    #[test]
    fn every_row_shows_its_elements_mark() {
        let mut app = crate::app::test_app();
        app.load_model(creabim_core::sample::furnished_house());
        let model = app.doc.model();
        let marks = row_marks(&app.left_state());
        let mut objects = 0;
        for e in model.iter() {
            if let Some(m) = marks.get(&e.id.0.to_string()) {
                let want = creabim_core::marks::mark_of(model, e.id);
                assert_eq!(*m, serde_json::json!(want), "{}", e.name);
                objects += usize::from(matches!(e.kind, ElementKind::Object(_)));
            }
        }
        assert!(objects > 0, "the furnished house has objects listed");
    }

    #[test]
    fn browser_rows_carry_marks_for_the_search() {
        let app = crate::app::test_app();
        let model = app.doc.model();
        let door = model
            .iter()
            .find(|e| matches!(&e.kind, ElementKind::Opening(o) if o.kind == creabim_core::OpeningKind::Door))
            .unwrap();
        let mark = creabim_core::marks::mark_of(model, door.id).expect("doors are marked");
        let left = app.left_state();
        let row = left["groups"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|g| g["rows"].as_array().unwrap())
            .find(|r| r["id"] == door.id.0.to_string())
            .unwrap();
        assert_eq!(row["mark"], mark.as_str());
    }
}

thread_local! {
    /// The part of the window the app draws itself, clear of the web panels
    /// (the browser, the bars), set each frame.
    static NATIVE: std::cell::Cell<Option<egui::Rect>> = const { std::cell::Cell::new(None) };
}

/// A window kept inside the part of the screen the app draws itself: web
/// panels paint over anything under them (MU28: the note editor slid
/// behind the browser).
pub(crate) fn window(title: impl Into<egui::WidgetText>) -> egui::Window<'static> {
    let w = egui::Window::new(title);
    match NATIVE.with(|n| n.get()) {
        Some(r) if r.width() > 200.0 && r.height() > 150.0 => w.constrain_to(r),
        _ => w,
    }
}

/// Take out of `items` (and their submenus) the actions whose id is, or
/// starts with, one of `ids` followed by `:` (a family, like
/// `new.schedule:3`); a submenu left empty goes too.
fn prune(items: &mut Vec<Item>, ids: &[&str]) {
    let gone = |id: &str| {
        ids.iter()
            .any(|d| id == *d || id.strip_prefix(*d).is_some_and(|r| r.starts_with(':')))
    };
    items.retain_mut(|it| match it {
        Item::Action { id, .. } => !gone(id),
        Item::Sub { items: sub, .. } => {
            prune(sub, ids);
            sub.iter()
                .any(|x| matches!(x, Item::Action { .. } | Item::Sub { .. }))
        }
        _ => true,
    });
    // no separator left at either end, nor two together
    while matches!(items.first(), Some(Item::Separator)) {
        items.remove(0);
    }
    while matches!(items.last(), Some(Item::Separator)) {
        items.pop();
    }
    let mut i = 1;
    while i < items.len() {
        if matches!(items[i], Item::Separator) && matches!(items[i - 1], Item::Separator) {
            items.remove(i);
        } else {
            i += 1;
        }
    }
}
