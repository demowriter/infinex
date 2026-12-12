use crate::{
    config::*,
    dock::{Cx, Dock},
    input::Input,
    runtime::ResultOf,
    ui::*,
};
use gpui::{prelude::*, *};

pub enum Edit {
    App(SavedApp),
    Group,
    Snippet(String),
    Action(String),
    Confirm(&'static str),
}
struct Field(&'static str, Entity<Input>);
impl Field {
    fn new(label: &'static str, value: &str, h: f32, c: &mut App) -> Self {
        Self(label, Input::new(label, value, h, c))
    }
    fn value(&self, c: &App) -> String {
        self.1.read(c).value.clone()
    }
    fn render(&self) -> Div {
        col()
            .flex_none()
            .gap(px(4.))
            .child(muted(self.0))
            .child(self.1.clone())
    }
}
struct Sub {
    id: String,
    kind: String,
    tone: String,
    fields: Vec<Field>,
}
impl Sub {
    fn new(s: &QuickSubAction, c: &mut App) -> Self {
        Self {
            id: s.id.clone(),
            kind: s.kind.clone(),
            tone: s.tone.clone(),
            fields: vec![
                Field::new("按钮名称", &s.label, 34., c),
                Field::new("目标或启动命令", &s.target, 74., c),
                Field::new("停止命令", &s.stop_target, 74., c),
                Field::new("启动文案", &s.start_label, 34., c),
                Field::new("停止文案", &s.stop_label, 34., c),
            ],
        }
    }
    fn read(&self, c: &App) -> ResultOf<QuickSubAction> {
        let get = |i: usize| self.fields[i].value(c);
        if get(0).trim().is_empty() || get(1).trim().is_empty() {
            return Err("请补全子按钮名称和目标".into());
        }
        Ok(QuickSubAction {
            id: self.id.clone(),
            kind: self.kind.clone(),
            tone: self.tone.clone(),
            label: get(0),
            target: get(1),
            stop_target: get(2),
            start_label: get(3),
            stop_label: get(4),
        })
    }
}
pub struct Form {
    edit: Edit,
    fields: Vec<Field>,
    kind: String,
    subs: Vec<Sub>,
}
const KINDS: [(&str, &str); 5] = [
    ("url", "网页"),
    ("folder", "目录"),
    ("cmd", "PowerShell"),
    ("tool", "工具集"),
    ("toggle", "启停"),
];
impl Form {
    fn new(edit: Edit, fields: Vec<Field>) -> Self {
        Self {
            edit,
            fields,
            kind: String::new(),
            subs: vec![],
        }
    }
    pub fn confirm(action: &'static str) -> Self {
        Self::new(Edit::Confirm(action), vec![])
    }
    pub fn group(c: &mut App) -> Self {
        Self::new(Edit::Group, vec![Field::new("分组名称", "", 36., c)])
    }
    pub fn app(item: SavedApp, c: &mut App) -> Self {
        let fields = vec![
            Field::new("显示名称", &item.name, 34., c),
            Field::new("启动参数", &item.args, 64., c),
            Field::new(
                "启动目标（可选）",
                item.launch_target.as_deref().unwrap_or(""),
                52.,
                c,
            ),
        ];
        Self::new(Edit::App(item), fields)
    }
    pub fn snippet(item: Option<&SnippetItem>, text: &str, c: &mut App) -> Self {
        Self::new(
            Edit::Snippet(item.map_or_else(generate_id, |s| s.id.clone())),
            vec![
                Field::new("片段标题", item.map_or("", |s| &s.title), 34., c),
                Field::new("标签", item.map_or("", |s| &s.tag), 34., c),
                Field::new("正文", item.map_or(text, |s| &s.content), 206., c),
            ],
        )
    }
    pub fn add_sub(&mut self, c: &mut App) {
        let item = QuickSubAction {
            id: generate_id(),
            kind: "url".into(),
            label: String::new(),
            target: String::new(),
            stop_target: String::new(),
            start_label: String::new(),
            stop_label: String::new(),
            tone: String::new(),
        };
        self.subs.push(Sub::new(&item, c))
    }
    pub fn action(item: Option<&QuickAction>, c: &mut App) -> Self {
        let mut f = Self::new(
            Edit::Action(item.map_or_else(generate_id, |a| a.id.clone())),
            vec![
                Field::new("名称", item.map_or("", |a| &a.name), 34., c),
                Field::new(
                    "目标地址、目录或命令",
                    item.map_or("", |a| &a.target),
                    70.,
                    c,
                ),
                Field::new("备注", item.map_or("", |a| &a.note), 34., c),
                Field::new(
                    "状态探测 URL（可选）",
                    item.map_or("", |a| &a.status_url),
                    34.,
                    c,
                ),
            ],
        );
        f.kind = item.map_or_else(|| "url".into(), |a| a.kind.clone());
        if let Some(a) = item {
            f.subs = a.actions.iter().map(|s| Sub::new(s, c)).collect()
        }
        f
    }
    pub(crate) fn apply(&self, d: &mut Dock, c: &mut Cx) -> ResultOf<()> {
        let get = |i: usize| self.fields[i].value(c);
        match &self.edit {
            Edit::App(a) => {
                let mut item = a.clone();
                if !get(0).trim().is_empty() {
                    item.name = get(0).trim().into()
                }
                item.args = get(1).trim().into();
                item.launch_target = Some(get(2).trim().to_owned()).filter(|s| !s.is_empty());
                if let Some(old) = d.cfg.saved_apps.iter_mut().find(|a| a.id == item.id) {
                    *old = item
                }
            }
            Edit::Group => {
                let name = get(0).trim().to_owned();
                if name.is_empty()
                    || name == "__auto_launch__"
                    || d.cfg.workspace_groups.contains(&name)
                {
                    return Err("请输入未使用的分组名".into());
                }
                d.cfg.workspace_groups.push(name.clone());
                d.group = Some(name);
            }
            Edit::Snippet(id) => {
                let content = get(2);
                if content.trim().is_empty() {
                    return Err("请填写片段正文".into());
                }
                let title = if get(0).trim().is_empty() {
                    content.chars().take(24).collect()
                } else {
                    get(0)
                };
                let item = SnippetItem {
                    id: id.clone(),
                    title,
                    content,
                    tag: get(1),
                };
                if let Some(old) = d.cfg.snippets.iter_mut().find(|s| s.id == *id) {
                    *old = item
                } else {
                    d.cfg.snippets.insert(0, item)
                }
            }
            Edit::Action(id) => {
                let actions = self
                    .subs
                    .iter()
                    .map(|s| s.read(c))
                    .collect::<ResultOf<Vec<_>>>()?;
                let name = get(0);
                let target = get(1);
                if name.trim().is_empty() || target.trim().is_empty() && actions.is_empty() {
                    return Err("请填写名称以及目标或子按钮".into());
                }
                let item = QuickAction {
                    id: id.clone(),
                    name,
                    target,
                    kind: self.kind.clone(),
                    note: get(2),
                    status_url: get(3),
                    actions,
                };
                if let Some(old) = d.cfg.quick_actions.iter_mut().find(|s| s.id == *id) {
                    *old = item
                } else {
                    d.cfg.quick_actions.insert(0, item)
                }
            }
            Edit::Confirm(action) => match *action {
                "清空文本历史" => d.st.clipboard_history.lock().unwrap().clear(),
                "清空图片历史" => d.st.clipboard_images.lock().unwrap().clear(),
                "清理已完成待办" => d.cfg.todos.retain(|t| !t.done),
                "清空便签" => {
                    d.cfg.quick_note.clear();
                    d.set_text("note", String::new(), c)
                }
                "删除分组" => {
                    if let Some(name) = d.group.take() {
                        d.cfg.workspace_groups.retain(|g| g != &name);
                        for item in &mut d.cfg.saved_apps {
                            if item.group == name {
                                item.group.clear()
                            }
                        }
                    }
                }
                _ => return Err("未知操作".into()),
            },
        }
        d.save();
        Ok(())
    }
    pub fn render(&self, ui: &Ui, labels: &[String]) -> AnyElement {
        let title = match &self.edit {
            Edit::App(_) => "编辑应用",
            Edit::Group => "新建分组",
            Edit::Snippet(_) => "常用片段",
            Edit::Action(_) => "快捷动作",
            Edit::Confirm(t) => *t,
        };
        let mut body = scroll("form");
        if let Edit::App(a) = &self.edit {
            let mut groups = row().flex_wrap();
            for g in std::iter::once(String::new()).chain(labels.iter().cloned()) {
                let label = if g.is_empty() {
                    "无分组".to_owned()
                } else {
                    g.clone()
                };
                groups = groups.child(ui.button(label, g == a.group, move |d, _, _| {
                    if let Edit::App(a) = &mut d.form.as_mut().unwrap().edit {
                        a.group = g.clone()
                    }
                }))
            }
            body = body
                .child(muted(a.exe_path.clone()))
                .child(groups)
                .child(ui.button(
                    if a.auto_launch {
                        "✓  参与一键启动"
                    } else {
                        "参与一键启动"
                    },
                    a.auto_launch,
                    |d, _, _| {
                        if let Edit::App(a) = &mut d.form.as_mut().unwrap().edit {
                            a.auto_launch = !a.auto_launch
                        }
                    },
                ));
        }
        if matches!(self.edit, Edit::Action(_)) {
            let mut kinds = row();
            for (id, label) in &KINDS[..4] {
                let key = *id;
                kinds = kinds.child(ui.button(*label, self.kind == key, move |d, _, _| {
                    d.form.as_mut().unwrap().kind = key.into()
                }));
            }
            body = body.child(kinds)
        }
        if matches!(self.edit, Edit::Confirm(_)) {
            body = body.child(
                ui.card()
                    .child(heading(format!("确定要{title}吗？")))
                    .child(muted("此操作无法撤销。")),
            )
        }
        for field in &self.fields {
            body = body.child(field.render())
        }
        if matches!(self.edit, Edit::Action(_)) {
            for (index, sub) in self.subs.iter().enumerate() {
                let mut kinds = row().flex_wrap();
                for (id, label) in KINDS {
                    if id == "tool" {
                        continue;
                    }
                    kinds = kinds.child(ui.button(label, sub.kind == id, move |d, _, _| {
                        d.form.as_mut().unwrap().subs[index].kind = id.into()
                    }))
                }
                let mut tone = row().child(muted("样式"));
                for (id, label) in [("", "普通"), ("primary", "强调"), ("danger", "警示")] {
                    tone = tone.child(ui.button(label, sub.tone == id, move |d, _, _| {
                        d.form.as_mut().unwrap().subs[index].tone = id.into()
                    }))
                }
                let mut block = ui
                    .card()
                    .child(
                        row()
                            .child(heading(format!("子按钮 {}", index + 1)))
                            .child(space())
                            .child(ui.button("上移", false, move |d, _, _| {
                                if index > 0 {
                                    d.form.as_mut().unwrap().subs.swap(index, index - 1)
                                }
                            }))
                            .child(ui.delete(move |d, _, _| {
                                d.form.as_mut().unwrap().subs.remove(index);
                            })),
                    )
                    .child(kinds)
                    .child(tone);
                for field in sub
                    .fields
                    .iter()
                    .take(if sub.kind == "toggle" { 5 } else { 2 })
                {
                    block = block.child(field.render())
                }
                body = body.child(block)
            }
            body = body.child(ui.button("＋  添加子按钮", false, |d, _, c| {
                d.form.as_mut().unwrap().add_sub(c)
            }))
        }
        let mut footer = row();
        if let Edit::App(a) = &self.edit {
            let id = a.id.clone();
            footer = footer.child(ui.button("取消记忆", false, move |d, _, _| {
                d.cfg.saved_apps.retain(|a| a.id != id);
                d.form = None;
                d.save();
            }));
        }
        footer = footer
            .child(space())
            .child(ui.cmd("取消", "back", false))
            .child(ui.button(
                if matches!(self.edit, Edit::Confirm(_)) {
                    "确认"
                } else {
                    "保存"
                },
                true,
                |d, w, c| {
                    if let Some(form) = d.form.take() {
                        if let Err(e) = form.apply(d, c) {
                            d.form = Some(form);
                            d.notify(e, c)
                        } else {
                            w.focus(&d.focus, c)
                        }
                    }
                },
            ));
        col()
            .flex_1()
            .min_h_0()
            .child(heading(title))
            .child(body)
            .child(footer)
            .into_any_element()
    }
}
