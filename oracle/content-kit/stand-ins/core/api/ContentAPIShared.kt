// The ContentAPI functions the quest kit's ContentAPI.kt (oracle/quest-kit/stand-ins/core/api/ContentAPI.kt) also
// defines: setVarp and setVarbit, which the original Quest and QuestRepository (Java) reach through ContentAPIKt, and
// getStatLevel. They live in a file of their own so that the quest kit's overlay replaces this one
// (oracle/quest-kit/stand-ins/core/api/ContentAPIShared.kt) and each function has one definition in either build.
// Both kits record them alike: "setVarp"/"setVarbit" with the player's oid, the index, the value and `save`, and
// "statLevel" with the skill; the varps and varbits set are kept for getVarp/getVarbit (Oracle.kitVar), and
// getStatLevel answers the case's "levels" and fails without the skill. The recording host
// (oracle/content-kit/hosts.rs) answers alike.
package core.api

import core.game.node.entity.player.Player

@JvmOverloads
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) {
    oracle.Rec.emit("setVarp", player.oid, varpIndex, value, save)
    oracle.Oracle.setKitVar("varps", varpIndex, value)
}

@JvmOverloads
fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) {
    oracle.Rec.emit("setVarbit", player.oid, varbitId, value, save)
    oracle.Oracle.setKitVar("varbits", varbitId, value)
}

fun getStatLevel(entity: core.game.node.entity.Entity, skill: Int): Int {
    oracle.Rec.emit("statLevel", skill)
    return core.game.node.entity.skill.Skills.level("levels", skill)
}
