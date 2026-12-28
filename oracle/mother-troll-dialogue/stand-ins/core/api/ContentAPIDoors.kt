// The kit's ContentAPIDoors.kt (hasLevelStat, the original text, which DesertTreasure's requirement check calls) plus
// compile-only stand-ins for the ContentAPI members the troll reunion's queued script names
// (ChatFatherAndMotherTrollDialogueFile, stage 13): the quest kit's queueScript records the queue and never runs the
// body, so none of the four is called; each throws if it ever is. At the kit file's path, so it replaces that file in
// this build only. Not a port of ContentAPI.
package core.api

import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.world.map.Location

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun hasLevelStat(player: Player, skill: Int, level: Int): Boolean { */
fun closeOverlay(player: Player) { throw IllegalStateException("closeOverlay is compile-only here") }
fun openOverlay(player: Player, overlay: Int) { throw IllegalStateException("openOverlay is compile-only here") }
fun delayScript(entity: Entity, ticks: Int): Boolean { throw IllegalStateException("delayScript is compile-only here") }
fun teleport(entity: Entity, loc: Location): Boolean { throw IllegalStateException("teleport is compile-only here") }
