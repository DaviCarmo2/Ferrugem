// SPDX-License-Identifier: LGPL-3.0-only

//! O que uma receita pede: um item, ou qualquer um de uma etiqueta.

use mod_api::{Host, Identifier, ItemKey, Registrar};

pub enum Kind {
    Item(ItemKey),
    Tag(&'static str),
}

impl Kind {
    /// Le `mod:item` ou `#mod:etiqueta`.
    pub fn of(registrar: &mut dyn Registrar, name: &'static str) -> Self {
        match name.strip_prefix('#') {
            Some(tag) => Self::Tag(tag),
            None => Self::Item(registrar.item_key(name)),
        }
    }

    pub fn holds(&self, host: &dyn Host, item: ItemKey) -> bool {
        match self {
            Self::Item(known) => *known == item,
            Self::Tag(tag) => {
                let key = Identifier::parse(tag).ok().and_then(|tag| host.tags().key(&tag));
                key.and_then(|key| host.tags().is_in_tag(item, key)) == Some(true)
            }
        }
    }
}
