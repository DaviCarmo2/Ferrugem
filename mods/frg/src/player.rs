// SPDX-License-Identifier: LGPL-3.0-only

//! O que os cliques fazem com o jogador: mensagens e itens na mao.

use mod_api::{EquipmentSlot, Hand, ItemStack, PlayerRef, ServerHost, Text};

pub fn say(host: &mut dyn ServerHost, player: PlayerRef, line: Text) {
    let _ = player.tell(host, line);
}

/// Troca o item da mao.
pub fn hold(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, stack: Option<ItemStack>) {
    if let Some(living) = host.living(player.entity()) {
        let _ = living.set_hand_item(host, hand, stack);
    }
}

/// Tira `count` da pilha na mao, exceto no modo criativo.
pub fn spend(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
    count: u32,
) {
    if player.has_infinite_materials(host) != Some(true) {
        hold(host, player, hand, stack.clone().shrink(count));
    }
}

/// Gasta um ponto de durabilidade do item na mao, exceto no modo criativo.
pub fn wear(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    let slot = match hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    if player.has_infinite_materials(host) != Some(true)
        && let Some(living) = host.living(player.entity())
    {
        living.hurt_and_break(host, slot, 1);
    }
}

pub fn other(hand: Hand) -> Hand {
    match hand {
        Hand::Main => Hand::Off,
        Hand::Off => Hand::Main,
    }
}
