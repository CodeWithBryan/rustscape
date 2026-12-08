package core.api

import core.game.node.entity.player.Player
import core.game.system.command.Privilege
import oracle.W

/** Adapter: a command definition is recorded by name; command handlers are not driven. */
interface Commands : ContentInterface {
    fun define(name: String, privilege: Privilege = Privilege.ADMIN, usage: String = "", description: String = "", handle: (Player, Array<String>) -> Unit) {
        W.emit("defineCommand", name, privilege.name)
    }

    fun defineCommands()
}
