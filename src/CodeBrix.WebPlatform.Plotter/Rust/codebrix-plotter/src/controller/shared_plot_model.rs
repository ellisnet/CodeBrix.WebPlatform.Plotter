//! `SharedPlotModel`: the one model a view and an application both hold.

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::fmt;
use std::rc::Rc;

use crate::{PlotModel, PlotterError};

/// A redraw request a view installs on a [`SharedPlotModel`].
pub type RedrawRequest = Rc<dyn Fn()>;

/// The ticket of one redraw request installed with
/// [`add_redraw_request`](SharedPlotModel::add_redraw_request) (no C# counterpart): the view that
/// installed it removes exactly its own request with it
/// ([`remove_redraw_request`](SharedPlotModel::remove_redraw_request)), whatever other views of the
/// same model do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RedrawToken(u64);

struct SharedInner {
    model: RefCell<PlotModel>,
    // None: nothing to do; Some(update_data): an invalidation is waiting (true wins over false).
    pending: Cell<Option<bool>>,
    redraw: RefCell<Vec<(RedrawToken, RedrawRequest)>>,
    next_token: Cell<u64>,
}

/// The message of a borrow that cannot be had just now.
const BUSY: &str = "the shared plot model is borrowed just now - it is being drawn or changed (a closure that runs INSIDE the model, \
                    such as a label formatter, a rendering decorator or a series' own code, runs while the model is borrowed): \
                    read the model through the value the closure is given, or use try_read / try_update and skip the work when they \
                    fail";

/// A [`PlotModel`] shared between the application and the views that show it (the Rust form of
/// C#'s model / `IPlotView` pair, where the model points at its view and the view at its model).
/// Cloning the handle clones the POINTER: every clone is the same model.
///
/// THE .NET RULE IS KEPT: nothing watches the model for changes; after changing it, call
/// [`invalidate_plot`](SharedPlotModel::invalidate_plot) (C# `model.InvalidatePlot(updateData)`):
/// `true` when the DATA changed, `false` when only the look or the layout did. That marks the
/// model as waiting and calls the redraw requests the views installed
/// ([`add_redraw_request`](SharedPlotModel::add_redraw_request)); a view then, when it next
/// draws, calls [`update_if_invalidated`](SharedPlotModel::update_if_invalidated) (which runs
/// `model.update(update_data)` once for any number of invalidations) and renders.
///
/// SEVERAL VIEWS of one model each install their own request and get a [`RedrawToken`] for it;
/// removing a request by its token never touches another view's (a page change that mounts the
/// new view before the old one is dropped keeps the new view's request).
///
/// BORROWING follows `RefCell`'s rules, and THE RULE FOR CLOSURES INSIDE THE MODEL: while the
/// model is drawn (or updated, or changed through [`update`](SharedPlotModel::update)) it is
/// mutably borrowed, so a closure the model calls during that time - a label formatter, a
/// rendering decorator, a series of the application's own - must NOT reach the model through this
/// handle: [`read`](SharedPlotModel::read), [`update`](SharedPlotModel::update),
/// [`borrow`](SharedPlotModel::borrow) and [`borrow_mut`](SharedPlotModel::borrow_mut) panic then
/// (with a message saying so), which aborts a browser page. The `try_` twins
/// ([`try_read`](SharedPlotModel::try_read), [`try_update`](SharedPlotModel::try_update),
/// [`try_borrow`](SharedPlotModel::try_borrow), [`try_borrow_mut`](SharedPlotModel::try_borrow_mut))
/// return `None` / an error instead: use them in any closure that may run inside the model.
/// `invalidate_plot` does not borrow the model, so it may be called while it is borrowed; the
/// redraw requests it calls must therefore only REQUEST a frame (as `CanvasLayers::request_redraw`
/// does), never draw at once.
///
/// ```
/// use codebrix_plotter::{PlotModel, SharedPlotModel};
///
/// let shared = SharedPlotModel::new(PlotModel { title: "Live".into(), ..Default::default() });
/// let for_the_view = shared.clone();
/// assert!(for_the_view.update_if_invalidated()); // a new model starts invalidated: first frame
/// shared.update(|m| m.subtitle = "updated".into());
/// shared.invalidate_plot(false);
/// assert_eq!(for_the_view.take_invalidation(), Some(false));
/// assert_eq!(for_the_view.read(|m| m.subtitle.clone()), "updated");
/// ```
#[derive(Clone)]
pub struct SharedPlotModel {
    inner: Rc<SharedInner>,
}

impl SharedPlotModel {
    /// A handle on a new shared model. The model starts INVALIDATED with data (`true`), so the
    /// first frame updates it.
    pub fn new(model: PlotModel) -> SharedPlotModel {
        SharedPlotModel {
            inner: Rc::new(SharedInner { model: RefCell::new(model), pending: Cell::new(Some(true)), redraw: RefCell::new(Vec::new()), next_token: Cell::new(1) }),
        }
    }

    /// Borrows the model to read it. PANICS (with a message saying why) while it is mutably
    /// borrowed - inside a closure the model calls while it is drawn, for example; use
    /// [`try_borrow`](SharedPlotModel::try_borrow) there (see the type's rule for closures).
    pub fn borrow(&self) -> Ref<'_, PlotModel> {
        self.inner.model.try_borrow().expect(BUSY)
    }

    /// Borrows the model to change it. PANICS (with a message saying why) while it is borrowed;
    /// use [`try_borrow_mut`](SharedPlotModel::try_borrow_mut) where that can happen.
    pub fn borrow_mut(&self) -> RefMut<'_, PlotModel> {
        self.inner.model.try_borrow_mut().expect(BUSY)
    }

    /// Borrows the model to read it, or an error saying why it cannot be borrowed just now (it
    /// is mutably borrowed: being drawn or changed).
    pub fn try_borrow(&self) -> Result<Ref<'_, PlotModel>, PlotterError> {
        self.inner.model.try_borrow().map_err(|_| PlotterError::new(BUSY))
    }

    /// Borrows the model to change it, or an error saying why it cannot be borrowed just now.
    pub fn try_borrow_mut(&self) -> Result<RefMut<'_, PlotModel>, PlotterError> {
        self.inner.model.try_borrow_mut().map_err(|_| PlotterError::new(BUSY))
    }

    /// Borrows the model while `f` reads it; `None` (instead of a panic) when it is mutably
    /// borrowed elsewhere just now.
    pub fn try_read<R>(&self, f: impl FnOnce(&PlotModel) -> R) -> Option<R> {
        self.inner.model.try_borrow().ok().map(|m| f(&m))
    }

    /// Borrows the model while `f` reads it. PANICS (with a message saying why) while the model
    /// is mutably borrowed; use [`try_read`](SharedPlotModel::try_read) in a closure that may
    /// run inside the model.
    pub fn read<R>(&self, f: impl FnOnce(&PlotModel) -> R) -> R {
        f(&self.borrow())
    }

    /// Borrows the model while `f` changes it. This does NOT invalidate the plot: call
    /// [`invalidate_plot`](SharedPlotModel::invalidate_plot) after it (as in .NET). PANICS (with a
    /// message saying why) while the model is borrowed; see
    /// [`try_update`](SharedPlotModel::try_update).
    pub fn update<R>(&self, f: impl FnOnce(&mut PlotModel) -> R) -> R {
        f(&mut self.borrow_mut())
    }

    /// Borrows the model while `f` changes it, or an error (and `f` is not called) when it is
    /// borrowed just now. Does NOT invalidate the plot.
    pub fn try_update<R>(&self, f: impl FnOnce(&mut PlotModel) -> R) -> Result<R, PlotterError> {
        self.try_borrow_mut().map(|mut m| f(&mut m))
    }

    /// Asks for the plot to be drawn again (C# `InvalidatePlot(updateData)`): `update_data`
    /// true when the data changed (the next draw runs `model.update(true)`), false when only the
    /// look or layout did. Several calls before a draw make one update, with data if any asked
    /// for it. Calls every installed redraw request.
    pub fn invalidate_plot(&self, update_data: bool) {
        let was = self.inner.pending.get();
        self.inner.pending.set(Some(update_data || was == Some(true)));
        // Copied out first: a request may add or remove requests.
        let hooks: Vec<RedrawRequest> = self.inner.redraw.borrow().iter().map(|(_, r)| r.clone()).collect();
        for hook in hooks {
            hook();
        }
    }

    /// True while an invalidation waits for a draw.
    pub fn is_invalidated(&self) -> bool {
        self.inner.pending.get().is_some()
    }

    /// Takes the waiting invalidation, if any: `Some(update_data)`, and clears it. A view that
    /// updates the model itself uses this; most use
    /// [`update_if_invalidated`](SharedPlotModel::update_if_invalidated).
    pub fn take_invalidation(&self) -> Option<bool> {
        self.inner.pending.take()
    }

    /// For the view, before it draws: when an invalidation is waiting, clears it and runs
    /// `model.update(update_data)`; returns whether it did. When the model is borrowed just now
    /// the invalidation stays waiting and nothing happens (false).
    pub fn update_if_invalidated(&self) -> bool {
        let Some(update_data) = self.inner.pending.get() else { return false };
        let Ok(mut model) = self.inner.model.try_borrow_mut() else { return false };
        self.inner.pending.set(None);
        model.update(update_data);
        true
    }

    /// Installs one more redraw request, called by every
    /// [`invalidate_plot`](SharedPlotModel::invalidate_plot) (the twin of C# `AttachPlotView`,
    /// for any number of views), and returns its token: remove exactly this request with
    /// [`remove_redraw_request`](SharedPlotModel::remove_redraw_request). It must only REQUEST a
    /// frame.
    pub fn add_redraw_request(&self, request: impl Fn() + 'static) -> RedrawToken {
        let token = RedrawToken(self.inner.next_token.get());
        self.inner.next_token.set(token.0 + 1);
        self.inner.redraw.borrow_mut().push((token, Rc::new(request)));
        token
    }

    /// Removes the redraw request of `token` (another view's requests stay); false when there
    /// was none with it (removed already).
    pub fn remove_redraw_request(&self, token: RedrawToken) -> bool {
        let mut list = self.inner.redraw.borrow_mut();
        let before = list.len();
        list.retain(|(t, _)| *t != token);
        list.len() != before
    }

    /// Installs THE redraw request of a model shown by one view at a time: it REPLACES every
    /// request installed before (also those of other views - with several views use
    /// [`add_redraw_request`](SharedPlotModel::add_redraw_request)). It must only REQUEST a frame.
    pub fn set_redraw_request(&self, request: impl Fn() + 'static) {
        self.clear_redraw_request();
        let _ = self.add_redraw_request(request);
    }

    /// Removes EVERY redraw request (with several views, a view removes only its own with
    /// [`remove_redraw_request`](SharedPlotModel::remove_redraw_request)).
    pub fn clear_redraw_request(&self) {
        // Taken out first: dropping a request may drop a view that removes its own.
        let old = std::mem::take(&mut *self.inner.redraw.borrow_mut());
        drop(old);
    }

    /// True when at least one redraw request is installed.
    pub fn has_redraw_request(&self) -> bool {
        !self.inner.redraw.borrow().is_empty()
    }

    /// How many redraw requests are installed (one per view that shows the model).
    pub fn redraw_request_count(&self) -> usize {
        self.inner.redraw.borrow().len()
    }

    /// True when two handles are the same model.
    pub fn ptr_eq(a: &SharedPlotModel, b: &SharedPlotModel) -> bool {
        Rc::ptr_eq(&a.inner, &b.inner)
    }
}

impl PartialEq for SharedPlotModel {
    /// Two handles are equal when they are the same model ([`SharedPlotModel::ptr_eq`]) - never
    /// by comparing the models' contents. So a handle can be a property of a Dioxus component
    /// (`#[component] fn Chart(model: SharedPlotModel) -> Element`): the component renders again
    /// when it is handed another model, not when the model it shows changes (that is what
    /// `invalidate_plot` is for).
    fn eq(&self, other: &SharedPlotModel) -> bool {
        SharedPlotModel::ptr_eq(self, other)
    }
}

impl From<PlotModel> for SharedPlotModel {
    fn from(model: PlotModel) -> SharedPlotModel {
        SharedPlotModel::new(model)
    }
}

impl fmt::Debug for SharedPlotModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SharedPlotModel")
            .field("pending", &self.inner.pending.get())
            .field("redraw_requests", &self.inner.redraw.try_borrow().map(|r| r.len()).unwrap_or(0))
            .finish_non_exhaustive()
    }
}
