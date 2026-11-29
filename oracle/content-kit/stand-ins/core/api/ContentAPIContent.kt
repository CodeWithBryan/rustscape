// ContentAPI members the ported content calls beyond the dialogue-dsl adapter (oracle/dialogue-dsl/Adapters.kt's
// core/api/ContentAPI.kt), inserted from the pinned ContentAPI.kt at generation time: isQuestComplete and
// sendGraphics. Top-level functions of package core.api, as in the original; their callees are stand-ins.
package core.api

import content.data.Quests
import core.game.node.entity.player.Player
import core.game.world.map.Location
import core.game.world.update.flag.context.Graphics

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun isQuestComplete(player: Player, quest: Quests): Boolean { */

/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun <G> sendGraphics(gfx: G, location: Location) { */
