#![expect(
    clippy::arbitrary_source_item_ordering,
    reason = "a macro can only be imported after its definition"
)]

macro_rules! vec_list_model {
    (
        $model:ident, $row:ident, $rows:ident, notify = $notify:ident
        $(, next = $next:ident)?
        $(, page = $page:ident)?
    ) => {
        impl ::qtbridge::QListModel for $model {
            type Item = $row;

            fn len(&self) -> usize {
                self.$rows.len()
            }

            fn get(&self, index: usize) -> Option<&Self::Item> {
                self.$rows.get(index)
            }

            fn set_unnotified(&mut self, index: usize, value: Self::Item) -> bool {
                self.$rows.get_mut(index).map(|row| *row = value).is_some()
            }

            fn push_unnotified(&mut self, value: Self::Item) {
                self.$rows.push(value);
            }

            fn pop_unnotified(&mut self) -> Option<Self::Item> {
                self.$rows.pop()
            }

            fn remove_unnotified(&mut self, index: usize) -> Self::Item {
                if index < self.$rows.len() {
                    self.$rows.remove(index)
                } else {
                    $row::default()
                }
            }

            fn reset_unnotified(&mut self) {
                self.$rows.clear();
                $(self.$rows.append(&mut self.$next);)?
            }
        }

        impl $model {
            fn bump(&mut self) {
                self.revision = self.revision.wrapping_add(1);
                self.$notify();
            }

            $(
                fn append_page(&mut self) {
                    for row in self.$page(self.$rows.len()) {
                        ::qtbridge::QListModelBase::push(self, row);
                    }

                    self.$notify();
                }
            )?
        }
    };
}

pub(super) use vec_list_model;

/// The parts that are the same in most models: `new` from the hub alone, and `drain`, which hands the
/// queued messages to `handle` and calls `$then` when there were any.
macro_rules! hub_model {
    ($model:ident) => {
        impl $model {
            pub fn new(hub: ::std::sync::Arc<$crate::hub::Hub>) -> Self {
                Self {
                    hub,
                    ..Self::default()
                }
            }
        }
    };
    ($model:ident, $mailbox:ident, $then:ident) => {
        impl $model {
            pub fn drain(&mut self) {
                let messages = self.hub.mail().$mailbox.take();

                if $crate::models::vec_model::handle_all(self, messages, Self::handle) {
                    self.$then();
                }
            }
        }
    };
}

pub(super) use hub_model;

/// `false` when nothing was queued, so there is nothing to notify.
pub fn handle_all<M, T>(
    model: &mut M,
    messages: Vec<T>,
    mut handle: impl FnMut(&mut M, T),
) -> bool {
    if messages.is_empty() {
        return false;
    }

    for message in messages {
        handle(model, message);
    }

    true
}

pub fn match_rows<R>(
    matches: &[usize],
    skip: usize,
    take: usize,
    row: impl Fn(usize) -> Option<R>,
) -> Vec<R> {
    matches
        .iter()
        .skip(skip)
        .take(take)
        .filter_map(|position| row(*position))
        .collect()
}

pub fn count_arg(count: i32) -> usize {
    usize::try_from(count).unwrap_or(0)
}
