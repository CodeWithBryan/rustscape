package content.global.skill.construction.decoration

import core.game.node.entity.player.Player

// Adapter: StaySeated.unseat; this corpus seats nobody.
class StaySeated { companion object { fun unseat(player: Player, b: Boolean) { throw oracle.W.unreached("StaySeated.unseat") } } }
