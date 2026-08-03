use egui::{InnerResponse, TextBuffer, Widget};
use std::borrow::Cow;
use std::path::{Path, PathBuf};

#[derive(Clone, PartialOrd, Ord, Eq, PartialEq)]
pub enum NewFileTree {
    Branch {
        path: PathBuf,
        children: Vec<NewFileTree>,
    },
    Leaf {
        filename: PathBuf,
    },
}

impl NewFileTree {
    pub fn build(path: &Path) -> Self {
        match path.is_dir() {
            true => Self::Branch {
                path: path.to_path_buf(),
                children: {
                    let mut children: Vec<Self> = std::fs::read_dir(path)
                        .map(|ok| {
                            ok.filter_map(|file| file.ok())
                                .map(|file| Self::build(&path.join(file.file_name())))
                                .collect()
                        })
                        .unwrap_or_default();
                    children.sort_unstable();
                    children
                },
            },
            false => Self::Leaf {
                filename: path.to_path_buf(),
            },
        }
    }
}

impl TreeView for NewFileTree {
    fn node(&self) -> Node<'_, Self> {
        match self {
            Self::Branch { path, children } => Node::Branch {
                name: path.file_name().unwrap().to_string_lossy(),
                children,
            },
            Self::Leaf { filename } => Node::Leaf {
                name: filename.file_name().unwrap().to_string_lossy(),
            },
        }
    }
}

pub enum ContextTreeEvent<'t, A, T: TreeView> {
    Clicked(Node<'t, T>),
    ContextAction(A, Node<'t, T>),
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Node<'t, T: TreeView> {
    Leaf {
        name: Cow<'t, str>,
    },
    Branch {
        name: Cow<'t, str>,
        children: &'t Vec<T>,
    },
}

pub trait TreeView: Sized + Clone {
    fn node(&self) -> Node<'_, Self>;
}

pub struct ContextTree<A, T: TreeView> {
    root: T,
    context: Box<dyn FnMut(&mut egui::Ui, &T) -> Option<A>>,
}

impl<Action, Tree> ContextTree<Action, Tree>
where
    Tree: TreeView,
{
    type Ctx = Box<dyn FnMut(&mut egui::Ui, &Tree) -> Option<Action>>;

    pub fn new<T: FnMut(&mut egui::Ui, &Tree) -> Option<Action> + 'static>(
        root: Tree,
        context: T,
    ) -> Self {
        Self {
            root,
            context: Box::new(context),
        }
    }

    fn ctx_menu<'t>(
        ui: &mut egui::Ui,
        ctx: &mut Self::Ctx,
        tree: &'t Tree,
    ) -> Option<ContextTreeEvent<'t, Action, Tree>> {
        ctx(ui, tree).and_then(|a| Some(ContextTreeEvent::ContextAction(a, tree.node())))
    }

    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
    ) -> InnerResponse<Option<ContextTreeEvent<'_, Action, Tree>>> {
        let mut action = None;
        let frame_response = egui::Frame::new().show(ui, |ui| {
            egui::ScrollArea::both()
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    Self::ui_inner(ui, &mut action, &mut self.context, &self.root);
                })
        });
        InnerResponse::new(action, frame_response.response)
    }

    fn ui_inner<'ctx, 't>(
        ui: &mut egui::Ui,
        action: &mut Option<ContextTreeEvent<'t, Action, Tree>>,
        ctx: &mut Self::Ctx,
        tree: &'t Tree,
    ) {
        match tree.node() {
            Node::Leaf { ref name } => {
                let response = egui::Button::new(name.as_str()).frame(false).ui(ui);

                response.context_menu(|ui| *action = Self::ctx_menu(ui, ctx, tree));

                if response.clicked() {
                    *action = Some(ContextTreeEvent::Clicked(tree.node()));
                }
            }
            Node::Branch {
                ref name,
                ref children,
            } => {
                let show_response = egui::CollapsingHeader::new(name.as_str()).show(ui, |ui| {
                    for child in children.iter() {
                        Self::ui_inner(ui, action, ctx, child);
                    }
                });

                show_response
                    .header_response
                    .context_menu(|ui| *action = Self::ctx_menu(ui, ctx, tree));
            }
        }
    }
}
