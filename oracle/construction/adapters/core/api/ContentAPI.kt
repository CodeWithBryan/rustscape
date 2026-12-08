@file:JvmName("ContentAPIKt")
package core.api

import content.data.Quests
import core.game.node.entity.player.Player
import core.tools.Log

// Adapter: the ContentAPI functions construction names. log is recorded; the rest are outside this corpus.
fun log(origin: Class<*>, type: Log, message: String) { oracle.W.emit("log", origin.simpleName, type.name, message) }
@JvmOverloads fun setVarp(player: Player, varp: Int, value: Int, save: Boolean = false) { throw oracle.W.unreached("setVarp") }
fun playAudio(player: Player, audio: Int) { throw oracle.W.unreached("playAudio") }
fun sendMessage(player: Player, message: String) { throw oracle.W.unreached("sendMessage") }
fun addItemOrDrop(player: Player, id: Int, amount: Int) { throw oracle.W.unreached("addItemOrDrop") }
fun sendDialogueLines(player: Player, vararg lines: String) { throw oracle.W.unreached("sendDialogueLines") }
fun isQuestComplete(player: Player, quest: Quests): Boolean { throw oracle.W.unreached("isQuestComplete") }
fun hasLevelStat(player: Player, skill: Int, level: Int): Boolean { throw oracle.W.unreached("hasLevelStat") }
fun anyInInventory(player: Player, vararg ids: Int): Boolean { throw oracle.W.unreached("anyInInventory") }
