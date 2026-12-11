package core.api

import core.game.node.entity.player.Player
import core.game.system.command.Privilege
import oracle.W

/** Adapter: the content interfaces ShootingStarPlugin implements; define() records and keeps the command. */
interface ContentInterface
interface LoginListener : ContentInterface { fun login(player: Player) }
interface TickListener : ContentInterface { fun tick() }
interface StartupListener : ContentInterface { fun startup() }
interface Commands : ContentInterface {
    fun define(name: String, privilege: Privilege = Privilege.ADMIN, usage: String = "", description: String = "", handle: (Player, Array<String>) -> Unit) {
        W.emit("define", name, privilege.name, usage, description)
        oracle.Oracle.commands[name] = handle
    }
    fun defineCommands()
}
