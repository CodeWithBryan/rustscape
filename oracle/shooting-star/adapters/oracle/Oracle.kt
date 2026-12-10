package oracle

import content.global.activity.shootingstar.ShootingStarPlugin
import content.global.activity.shootingstar.StarBonus
import content.global.activity.shootingstar.StarChartPlugin
import content.global.activity.shootingstar.StarSpriteDialogue
import core.ServerConstants
import core.game.component.Component
import core.game.component.ComponentPlugin
import core.game.dialogue.DialogueFile
import core.game.interaction.OptionHandler
import core.game.node.Node
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.node.scenery.Scenery
import core.game.system.task.Pulse
import core.game.system.timer.RSTimer
import org.json.simple.JSONArray
import org.json.simple.JSONObject
import org.json.simple.parser.JSONParser

/** Drives the unmodified shooting-star classes over the recording world: one case per class loader (Boot). */
object Oracle {
    @JvmField var pulse: Pulse? = null
    @JvmField var file: DialogueFile? = null
    @JvmField var bonus: RSTimer? = null
    @JvmField var component: ComponentPlugin? = null
    @JvmField var option: OptionHandler? = null
    @JvmField val commands = HashMap<String, (Player, Array<String>) -> Unit>()
    @JvmField val listeners = HashMap<String, (Player, Node) -> Boolean>()
    private var plugin: ShootingStarPlugin? = null
    private var sprite: StarSpriteDialogue? = null

    @JvmStatic
    fun run(line: String): String {
        val c = JSONParser().parse(line) as JSONObject
        W.state = JSONParser().parse((c["state"] as JSONObject).toJSONString()) as JSONObject
        Boot.seedMath(W.number("mathSeed", 0).toLong())
        Draws.answer = java.util.function.IntUnaryOperator { bound ->
            val v = W.draw("kotlin")
            W.emit("kotlinRandom", bound, v)
            v
        }
        ServerConstants.SHOOTING_STAR_RING = W.flag("ring")
        val player = Player()
        val results = JSONArray()
        for (o in c["ops"] as JSONArray) {
            val op = o as JSONObject
            W.trace = JSONArray()
            val result = JSONObject()
            try {
                val value = step(op, player)
                if (value != null) result["result"] = value
            } catch (e: RuntimeException) {
                result["throws"] = if (e is NullPointerException) "Null" else e.javaClass.simpleName
            }
            result["trace"] = W.trace
            result["snapshot"] = snapshot()
            results.add(result)
        }
        c["expected"] = results
        return c.toJSONString()
    }

    private fun star() = ShootingStarPlugin.getStar()

    private fun int(op: JSONObject, key: String) = (op[key] as Number).toInt()

    private fun step(op: JSONObject, player: Player): Any? {
        when (val kind = op["op"] as String) {
            "init" -> {
                val p = ShootingStarPlugin()
                plugin = p
                p.defineListeners()
                p.defineCommands()
            }
            "state" -> {
                // A copy: the calls write to the world, the case keeps its declared operation.
                val set = JSONParser().parse((op["set"] as JSONObject).toJSONString()) as JSONObject
                for ((k, v) in set) W.put(k as String, v)
            }
            "set" -> {
                val s = star()
                (op["level"] as Number?)?.let { s.level = content.global.activity.shootingstar.ShootingStarType.values()[it.toInt()] }
                (op["location"] as String?)?.let { s.location = it }
                (op["maxDust"] as Number?)?.let { s.maxDust = it.toInt() }
                (op["dustLeft"] as Number?)?.let { s.dustLeft = it.toInt() }
                (op["ticks"] as Number?)?.let { s.ticks = it.toInt() }
                (op["discovered"] as Boolean?)?.let { s.isDiscovered = it }
                (op["spawned"] as Boolean?)?.let { s.isSpawned = it }
                (op["spriteSpawned"] as Boolean?)?.let { s.spriteSpawned = it }
                (op["firstStar"] as Boolean?)?.let { s.firstStar = it }
            }
            "tick" -> repeat((op["n"] as Number?)?.toInt() ?: 1) { plugin!!.tick() }
            "login" -> plugin!!.login(player)
            "startup" -> plugin!!.startup()
            "read" -> return listeners["SCENERY:read"]!!(player, star().starObject)
            "mine" -> return listeners["SCENERY:mine"]!!(player, star().starObject)
            "prospect" -> return listeners["SCENERY:prospect"]!!(player, star().starObject)
            "ring" -> return listeners["ITEM:" + op["option"]]!!(player, Item(14652))
            "update" -> return pulse!!.update()
            "stop" -> pulse!!.stop()
            "handle" -> file!!.handle(0, int(op, "button"))
            "command" -> {
                val args = (op["args"] as JSONArray?)?.map { it as String }?.toTypedArray() ?: arrayOf(op["name"] as String)
                commands[op["name"] as String]!!(player, args)
            }
            "spriteOpen" -> {
                sprite = StarSpriteDialogue(player)
                return sprite!!.open(star().starSprite)
            }
            "spriteHandle" -> return sprite!!.handle(0, int(op, "button"))
            "newBonus" -> bonus = StarBonus()
            "bonusRun" -> return bonus!!.run(player)
            "bonusSave" -> {
                val root = JSONObject()
                (bonus as StarBonus).save(root, player)
                return root
            }
            "bonusParse" -> {
                val root = JSONObject()
                root["ticksLeft"] = op["value"]
                (bonus as StarBonus).parse(root, player)
            }
            "chartInit" -> StarChartPlugin().newInstance(null)
            "chartLook" -> return option!!.handle(player, star().starObject, "look-at")
            "chartButton" -> return component!!.handle(player, Component(104), 0, int(op, "button"), -1, -1)
            else -> throw IllegalArgumentException(kind)
        }
        return null
    }

    private fun snapshot(): JSONObject {
        val out = JSONObject()
        if (plugin != null) {
            val s = star()
            val star = JSONObject()
            star["level"] = s.level.ordinal
            star["location"] = s.location
            star["maxDust"] = s.maxDust
            star["dustLeft"] = s.dustLeft
            star["discovered"] = s.isDiscovered
            star["ticks"] = s.ticks
            star["spawned"] = s.isSpawned
            star["spriteSpawned"] = s.spriteSpawned
            star["firstStar"] = s.firstStar
            star["bots"] = s.selfBots.size
            star["active"] = s.activePlayers.size
            val obj: Scenery = s.starObject
            star["object"] = W.list(arrayOf<Any>(obj.serial, obj.id, obj.isActive))
            star["miningLevel"] = s.miningLevel
            out["star"] = star
        }
        file?.let { out["fileStage"] = it.stage }
        sprite?.let { out["spriteStage"] = it.getStage() }
        (bonus as StarBonus?)?.let { out["bonus"] = it.ticksLeft }
        pulse?.let { out["pulse"] = it.isRunning }
        return out
    }
}
