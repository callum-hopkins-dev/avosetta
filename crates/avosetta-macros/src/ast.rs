use proc_macro2::Ident;
use syn::{Expr, ExprPath, LitStr, Pat, Stmt};

pub struct Group(pub Vec<Node>);

pub enum Node {
    Element(Element),

    Interp(Interp),

    Literal(LitStr),
}

pub struct Element {
    pub name: Name,
    pub attrs: Attrs,
    pub body: Option<Group>,
}

#[derive(Default)]
pub struct Attrs {
    pub class: Option<Expr>,
    pub style: Option<Expr>,
    pub other: Vec<Attr>,

    pub spread: Option<Expr>,
}

pub struct Attr {
    pub name: Name,
    pub expr: Expr,
}

pub enum Name {
    Ident(Ident),

    Literal(LitStr),
}

impl std::fmt::Display for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ident(x) => std::fmt::Display::fmt(&x, f),
            Self::Literal(x) => std::fmt::Display::fmt(&x.value(), f),
        }
    }
}

pub enum Interp {
    Component(Component),

    Expr(Expr),

    Stmt(Stmt),

    If(If),

    For(For),

    While(While),

    Loop(Loop),

    Match(Match),
}

pub struct Component {
    pub expr: ExprPath,
    pub props: Props,
    pub body: Option<Group>,
}

#[derive(Default)]
pub struct Props {
    pub fields: Vec<Field>,
    pub attrs: Attrs,
}

pub struct Field {
    pub ident: Ident,
    pub expr: Expr,
}

pub struct If {
    pub condition: Expr,
    pub body: Group,
    pub else_branch: Option<Else>,
}

pub enum Else {
    If(Box<If>),
    Body(Group),
}

pub struct For {
    pub pat: Pat,
    pub iter: Expr,
    pub body: Group,
}

pub struct While {
    pub condition: Expr,
    pub body: Group,
}

pub struct Loop {
    pub body: Group,
}

pub struct Match {
    pub expr: Expr,
    pub arms: Vec<Arm>,
}

pub struct Arm {
    pub pattern: Pat,
    pub guard: Option<Expr>,
    pub body: Group,
}
