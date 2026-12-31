//! For the crate's own unit tests: a page drawn on the host, without a browser, and what it shows
//! written as HTML ([`TestPage`]); an attach that is under way ([`Attaching`]); and a future polled
//! by hand ([`Poller`]).

use std::future::Future;
use std::pin::{pin, Pin};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use codebrix_webplatform_types::attach;

use dioxus::core::{Attribute, AttributeValue, DynamicNode, NoOpMutations, ScopeState, TemplateAttribute, TemplateNode, VNode, VirtualDom};
use dioxus::prelude::Element;

/// A page of the given root component, drawn once.
pub(crate) struct TestPage {
    dom: VirtualDom,
}

impl TestPage {
    pub(crate) fn new(page: fn() -> Element) -> TestPage {
        let mut dom = VirtualDom::new(page);
        dom.rebuild_in_place();
        TestPage { dom }
    }

    /// Lets the page's tasks run and draws what they changed, until nothing is left to do.
    pub(crate) fn settle(&mut self) {
        while poll_once(self.dom.wait_for_work()).is_ready() {
            self.dom.render_immediate(&mut NoOpMutations);
        }
    }

    /// What the page shows, as HTML. An empty place shows nothing; an attribute with a namespace (an
    /// inline style) is written with it, so that a test sees it.
    pub(crate) fn html(&self) -> String {
        let mut html = String::new();
        self.write_scope(self.dom.base_scope(), &mut html);
        html
    }

    fn write_scope(&self, scope: &ScopeState, html: &mut String) {
        self.write_vnode(scope.root_node(), html);
    }

    fn write_vnode(&self, vnode: &VNode, html: &mut String) {
        for root in vnode.template.roots {
            self.write_node(vnode, root, html);
        }
    }

    fn write_node(&self, vnode: &VNode, node: &TemplateNode, html: &mut String) {
        match node {
            TemplateNode::Text { text } => html.push_str(text),
            TemplateNode::Dynamic { id } => match &vnode.dynamic_nodes[*id] {
                DynamicNode::Text(text) => html.push_str(&text.value),
                DynamicNode::Placeholder(_) => {}
                DynamicNode::Fragment(nodes) => nodes.iter().for_each(|node| self.write_vnode(node, html)),
                DynamicNode::Component(component) => {
                    self.write_scope(component.mounted_scope(*id, vnode, &self.dom).expect("the component is drawn"), html);
                }
            },
            TemplateNode::Element { tag, attrs, children, .. } => {
                html.push_str(&format!("<{tag}"));
                for attribute in *attrs {
                    match attribute {
                        TemplateAttribute::Static { name, value, namespace } => write_attribute(name, *namespace, value, html),
                        TemplateAttribute::Dynamic { id } => vnode.dynamic_attrs[*id].iter().for_each(|attribute| write_dynamic_attribute(attribute, html)),
                    }
                }
                html.push('>');
                for child in *children {
                    self.write_node(vnode, child, html);
                }
                html.push_str(&format!("</{tag}>"));
            }
        }
    }
}

fn write_dynamic_attribute(attribute: &Attribute, html: &mut String) {
    let value = match &attribute.value {
        AttributeValue::Text(value) => value.clone(),
        AttributeValue::Float(value) => value.to_string(),
        AttributeValue::Int(value) => value.to_string(),
        AttributeValue::Bool(value) => value.to_string(),
        AttributeValue::Listener(_) | AttributeValue::Any(_) | AttributeValue::None => return,
    };
    write_attribute(attribute.name, attribute.namespace, &value, html);
}

fn write_attribute(name: &str, namespace: Option<&str>, value: &str, html: &mut String) {
    match namespace {
        Some(namespace) => html.push_str(&format!(" {namespace}:{name}=\"{value}\"")),
        None => html.push_str(&format!(" {name}=\"{value}\"")),
    }
}

/// The application is being attached to a page that arrived already drawn, for as long as this value
/// lives; dropping it is the end of the attach, also when a test fails in between.
pub(crate) struct Attaching(());

impl Attaching {
    pub(crate) fn begin() -> Attaching {
        attach::begin();
        Attaching(())
    }
}

impl Drop for Attaching {
    fn drop(&mut self) {
        attach::end();
    }
}

/// Polls a future by hand and counts how often it asked to be polled again.
#[derive(Default)]
pub(crate) struct Poller(Arc<Woken>);

#[derive(Default)]
struct Woken(AtomicUsize);

impl Wake for Woken {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

impl Poller {
    pub(crate) fn poll<F: Future>(&self, future: Pin<&mut F>) -> Poll<F::Output> {
        future.poll(&mut Context::from_waker(&Waker::from(self.0.clone())))
    }

    pub(crate) fn woken(&self) -> usize {
        self.0 .0.load(Ordering::SeqCst)
    }
}

/// Polls a future once.
fn poll_once<F: Future>(future: F) -> Poll<F::Output> {
    pin!(future).poll(&mut Context::from_waker(Waker::noop()))
}
