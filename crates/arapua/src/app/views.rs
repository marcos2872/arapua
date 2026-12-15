//! Views filhas do `Root`: sidebar, workspace e inspetor.
//!
//! Cada filha observa o `Root`: toda notificação do `Root` (mudança de estado ou de tela) a
//! mantém em sincronia, igual ao que era quando tudo desenhava junto. O caminho quente do
//! terminal foge dessa regra: saída de PTY e pisca do cursor avisam só o workspace, então
//! sidebar e inspetor continuam em cache (o `Root` nem redesenha).

use super::*;

/// View da sidebar: delega o desenho ao `Root` e observa as notificações dele.
#[derive(Debug)]
pub(super) struct SidebarView {
    root: WeakEntity<Root>,
    _observa: Subscription,
}

impl SidebarView {
    pub(super) fn novo(root: Entity<Root>, cx: &mut Context<Self>) -> Self {
        let observa = cx.observe(&root, |_, _, cx| cx.notify());
        Self {
            root: root.downgrade(),
            _observa: observa,
        }
    }
}

impl Render for SidebarView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(root) = self.root.upgrade() else {
            return div().into_any_element();
        };
        root.update(cx, |root, cx| root.sidebar_element(cx))
    }
}

/// View do workspace: a árvore de splits e os painéis (inclui o desenho do terminal).
#[derive(Debug)]
pub(super) struct WorkspaceView {
    root: WeakEntity<Root>,
    _observa: Subscription,
}

impl WorkspaceView {
    pub(super) fn novo(root: Entity<Root>, cx: &mut Context<Self>) -> Self {
        let observa = cx.observe(&root, |_, _, cx| cx.notify());
        Self {
            root: root.downgrade(),
            _observa: observa,
        }
    }
}

impl Render for WorkspaceView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(root) = self.root.upgrade() else {
            return div().into_any_element();
        };
        root.update(cx, |root, cx| root.workspace_element(cx))
    }
}

/// View do inspetor: notificações ou resumo do git.
#[derive(Debug)]
pub(super) struct InspectorView {
    root: WeakEntity<Root>,
    _observa: Subscription,
}

impl InspectorView {
    pub(super) fn novo(root: Entity<Root>, cx: &mut Context<Self>) -> Self {
        let observa = cx.observe(&root, |_, _, cx| cx.notify());
        Self {
            root: root.downgrade(),
            _observa: observa,
        }
    }
}

impl Render for InspectorView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(root) = self.root.upgrade() else {
            return div().into_any_element();
        };
        root.update(cx, |root, cx| root.inspector_element(cx))
    }
}

impl Root {
    /// Cria as views filhas e as deixa observando o `Root`.
    ///
    /// Fica fora do `Root::new` porque o contexto de um `cx.new` ainda não tem o próprio
    /// `Entity<Root>` registrado (`cx.entity()` só vale depois que o `Root` é inserido).
    pub(super) fn criar_views(&mut self, cx: &mut Context<Self>) {
        let root = cx.entity();
        self.sidebar_view = Some(cx.new(|cx| SidebarView::novo(root.clone(), cx)));
        self.workspace_view = Some(cx.new(|cx| WorkspaceView::novo(root.clone(), cx)));
        self.inspector_view = Some(cx.new(|cx| InspectorView::novo(root, cx)));
    }

    /// Avisa só o workspace: saída de PTY ou pisca do cursor não mexem em sidebar nem inspetor.
    pub(super) fn avisar_workspace(&self, cx: &mut Context<Self>) {
        if let Some(view) = &self.workspace_view {
            view.update(cx, |_, cx| cx.notify());
        }
    }

    /// Avisa só o inspetor: o resumo do git chegou sem mudar mais nada da janela.
    pub(super) fn avisar_inspetor(&self, cx: &mut Context<Self>) {
        if let Some(view) = &self.inspector_view {
            view.update(cx, |_, cx| cx.notify());
        }
    }
}
