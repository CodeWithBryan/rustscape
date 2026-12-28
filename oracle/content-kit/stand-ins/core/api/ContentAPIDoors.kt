// ContentAPI's hasLevelStat, the original text (its read, the static level, is the kit Skills' recorded
// getStaticLevel), for content that checks a level outside a listener (Desert Treasure's requirement check). A file of
// its own at the listener kit's ContentAPIDoors.kt path, so a listener build's file (hasLevelStat, anyInEquipment and
// handleAutowalkDoor) takes its place and each function has one definition; only the ports that call it load it.
package core.api

import core.game.node.entity.player.Player

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun hasLevelStat(player: Player, skill: Int, level: Int): Boolean { */
