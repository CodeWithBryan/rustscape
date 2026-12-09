package core.api

import core.game.node.entity.player.Player
import oracle.W

// Adapters: each answers from the case's declared state or records its call.

@JvmOverloads
fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1) { W.emit("audio", id, delay, loops) }
