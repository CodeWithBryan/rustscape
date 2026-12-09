package core.api

import core.game.node.entity.player.Player
import core.game.system.command.Privilege

/** Adapter: the command interface LunarListeners implements; its commands are not run by the corpus. */
interface Commands {
    fun define(name: String, privilege: Privilege = Privilege.ADMIN, usage: String = "", description: String = "", handle: (Player, Array<String>) -> Unit) { }
    fun defineCommands()
}
