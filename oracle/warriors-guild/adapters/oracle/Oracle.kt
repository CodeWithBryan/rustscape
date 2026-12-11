package oracle

import content.region.asgarnia.burthorpe.handlers.wguild.WGuildListeners
import content.region.asgarnia.burthorpe.handlers.wguild.WarriorsGuild
import content.region.asgarnia.burthorpe.handlers.wguild.animator.AnimatedArmour
import content.region.asgarnia.burthorpe.handlers.wguild.animator.AnimationRoom
import content.region.asgarnia.burthorpe.handlers.wguild.barrel.BarrelRoom
import content.region.asgarnia.burthorpe.handlers.wguild.catapult.CatapultRoom
import content.region.asgarnia.burthorpe.handlers.wguild.cyclopes.CyclopesRoom
import content.region.asgarnia.burthorpe.handlers.wguild.dummy.DummyRoom
import content.region.asgarnia.burthorpe.handlers.wguild.shot.DustHandListeners
import content.region.asgarnia.burthorpe.handlers.wguild.shot.ShotPutRoom
import core.game.component.Component
import core.game.component.ComponentPlugin
import core.game.dialogue.DialoguePlugin
import core.game.interaction.NodeUsageEvent
import core.game.interaction.OptionHandler
import core.game.interaction.UseWithHandler
import core.game.node.Node
import core.game.node.entity.combat.BattleState
import core.game.node.entity.combat.CombatStyle
import core.game.node.entity.npc.NPC
import core.game.node.entity.player.Player
import core.game.node.item.GroundItem
import core.game.node.item.Item
import core.game.node.scenery.Scenery
import core.game.system.task.Pulse
import core.game.world.map.Location
import core.game.world.map.zone.MapZone
import org.json.simple.JSONArray
import org.json.simple.JSONObject
import org.json.simple.parser.JSONParser

/** Drives the unmodified Warriors' Guild classes over the recording world: one case per class loader (Boot). */
object Oracle {
    @JvmField val handlers = HashMap<String, Any>()
    @JvmField val listeners = HashMap<String, (Player, Node) -> Boolean>()
    @JvmField var useWith: UseWithHandler? = null
    @JvmField var component: ComponentPlugin? = null
    @JvmField val pending = ArrayList<Pulse>()
    @JvmField val active = ArrayList<Pulse>()
    @JvmField val npcs = ArrayList<NPC>()
    private val zones = HashMap<String, MapZone>()
    private var dialogue: DialoguePlugin? = null
    private val players = ArrayList<Player>()

    @JvmStatic
    fun run(line: String): String {
        val c = JSONParser().parse(line) as JSONObject
        W.state = JSONParser().parse((c["state"] as JSONObject).toJSONString()) as JSONObject
        for (i in 0 until (W.state["players"] as JSONArray).size) players.add(Player(i))
        val results = JSONArray()
        for (o in c["ops"] as JSONArray) {
            val op = o as JSONObject
            W.trace = JSONArray()
            val result = JSONObject()
            try {
                val value = step(op)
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

    private fun int(op: JSONObject, key: String) = (op[key] as Number).toInt()
    private fun who(op: JSONObject) = players[(op["who"] as Number?)?.toInt() ?: 0]
    private fun loc(op: JSONObject, key: String) = Location.of(op[key])
    private fun scenery(op: JSONObject) =
        Scenery(int(op, "id"), loc(op, "at"), (op["type"] as Number?)?.toInt() ?: 10, (op["rotation"] as Number?)?.toInt() ?: 0)
    private fun armour() = npcs.last { it is AnimatedArmour }
    private fun guildPrivate(cls: Class<*>, name: String): Any? {
        val f = cls.getDeclaredField(name)
        f.isAccessible = true
        return f.get(null)
    }
    private fun field(o: Any, cls: Class<*>, name: String): Any? {
        val f = cls.getDeclaredField(name)
        f.isAccessible = true
        return f.get(o)
    }

    private fun step(op: JSONObject): Any? {
        val p = who(op)
        when (val kind = op["op"] as String) {
            "init" -> for (name in op["classes"] as JSONArray) when (named(name as String)) {
                "guild" -> WarriorsGuild().newInstance(null)
                "listeners" -> WGuildListeners().defineListeners()
                "dust" -> DustHandListeners().defineListeners()
                "dummy" -> DummyRoom().newInstance(null)
                "shot" -> ShotPutRoom()
                "animation" -> zones["animation"] = AnimationRoom().also { it.newInstance(null) }
                "cyclopes" -> zones["cyclopes"] = CyclopesRoom().also { it.newInstance(null) }
                "barrel" -> zones["barrel"] = BarrelRoom().also { it.newInstance(null) }
                "catapult" -> zones["catapult"] = CatapultRoom().also { it.newInstance(null) }
                else -> throw IllegalArgumentException(name)
            }
            "tick" -> repeat((op["n"] as Number?)?.toInt() ?: 1) {
                active.addAll(pending)
                pending.clear()
                for (pulse in ArrayList(active)) if (pulse.update()) active.remove(pulse)
            }
            "set" -> {
                val set = JSONParser().parse((op["set"] as JSONObject).toJSONString()) as JSONObject
                for ((k, v) in set) W.state[k as String] = v
                (op["player"] as JSONObject?)?.let { p.load(JSONParser().parse(it.toJSONString()) as JSONObject) }
            }
            "claimOpen" -> {
                val d = WarriorsGuild.ClaimTokenDialogue(p)
                dialogue = d
                return d.open(int(op, "npc"))
            }
            "handle" -> return dialogue!!.handle(0, int(op, "button"))
            "shotOpen" -> {
                val d = ShotPutRoom(p)
                dialogue = d
                return d.open(op["low"] as Boolean)
            }
            "kamOpen" -> {
                val cls = Class.forName("content.region.asgarnia.burthorpe.handlers.wguild.cyclopes.CyclopesRoom\$KamfreenaDial")
                val ctor = cls.getDeclaredConstructor(Player::class.java)
                ctor.isAccessible = true
                val d = ctor.newInstance(p) as DialoguePlugin
                dialogue = d
                return d.open(int(op, "index"))
            }
            "npcOption" -> {
                val option = op["option"] as String
                val handler = (handlers["npc:${int(op, "npc")}:option:$option"] ?: handlers["npc:claim-tokens"]) as OptionHandler
                return handler.handle(p, NPC(int(op, "npc"), Location(2860, 3540, 0)), option)
            }
            "equip", "unequip" -> return listeners["$kind:8856"]!!(p, Item(8856))
            "dust" -> return listeners["dust-hands:8865"]!!(p, Item(8865, (op["amount"] as Number?)?.toInt() ?: 1))
            "scenery" -> {
                val option = op["option"] as String
                return (handlers["scenery:${int(op, "id")}:option:$option"] as OptionHandler).handle(p, scenery(op), option)
            }
            "item" -> {
                val option = op["option"] as String
                val id = int(op, "id")
                val node: Item = if (op["ground"] == true) GroundItem(Item(id), loc(op, "at"), 0, p) else Item(id)
                return (handlers["item:$id:option:$option"] as OptionHandler).handle(p, node, option)
            }
            "destination" -> {
                val handler = handlers["scenery:${int(op, "id")}:option:throw"] as OptionHandler
                return handler.getDestination(p, scenery(op))?.json()
            }
            "use" -> return useWith!!.handle(NodeUsageEvent(p, Item(int(op, "item")), scenery(op)))
            "component" -> return component!!.handle(p, Component(411), 0, int(op, "button"), 0, 0)
            "armourTick" -> armour().handleTickActions()
            "armourImpact" -> armour().onImpact(players[int(op, "by")], BattleState())
            "armourAttackable" -> return armour().isAttackable(players[int(op, "by")], CombatStyle.MELEE, true)
            "armourDeath" -> armour().finalizeDeath((op["killer"] as Number?)?.let { players[it.toInt()] })
            "zone" -> {
                val zone = zones[op["zone"] as String]!!
                when (op["event"] as String) {
                    "enter" -> return zone.enter(p)
                    "leave" -> return zone.leave(p, op["logout"] == true)
                    "death" -> return zone.death(NPC(int(op, "npc"), loc(op, "at")), p)
                    "moved" -> zone.locationUpdate(p, loc(op, "last"))
                }
            }
            "logout" -> for (l in ArrayList(p.logoutListeners.values)) l.invoke(p)
            else -> throw IllegalArgumentException(kind)
        }
        return null
    }

    private fun value(v: Any?): Any? = W.value(v)

    private fun snapshot(): JSONObject {
        val out = JSONObject()
        val ps = JSONArray()
        for (p in players) {
            val s = JSONObject()
            s["tokens"] = p.tokens
            val held = JSONObject()
            for ((k, v) in p.held) held[k.toString()] = v
            s["held"] = held
            val eq = JSONObject()
            for ((k, v) in p.equipment.slots) eq[k.toString()] = v
            s["equipment"] = eq
            s["energy"] = W.bits(p.energy)
            s["location"] = p.location?.json()
            val attrs = JSONObject()
            for ((k, v) in p.attributes) attrs[k] = value(v)
            s["attributes"] = attrs
            s["logout"] = W.list(p.logoutListeners.keys.sorted().toTypedArray())
            s["equipmentLock"] = p.locks.equipmentLock?.message
            ps.add(s)
        }
        out["players"] = ps
        val pulses = JSONArray()
        for (pulse in active + pending) {
            val name = pulse.javaClass.name
            pulses.add(W.list(arrayOf(name.substring(name.lastIndexOf('.') + 1), pulse.isRunning, pulse.delay, pulse.ticksPassed)))
        }
        out["pulses"] = pulses
        val wg = "content.region.asgarnia.burthorpe.handlers.wguild"
        if ("dummy" in initialised()) {
            val cls = Class.forName("$wg.dummy.DummyRoom")
            out["dummy"] = (guildPrivate(cls, "dummy") as Enum<*>?)?.ordinal
            out["timeStamp"] = guildPrivate(cls, "timeStamp")
        }
        for ((key, cls, list, pulse) in listOf(
            arrayOf("cyclopes", "$wg.cyclopes.CyclopesRoom", "PLAYERS", "PULSE"),
            arrayOf("barrel", "$wg.barrel.BarrelRoom", "players", "pulse"),
            arrayOf("catapult", "$wg.catapult.CatapultRoom", "players", "pulse"),
        )) {
            if (key !in zones) continue
            val c = Class.forName(cls)
            out[key] = W.list((guildPrivate(c, list) as List<*>).map { (it as Player).idx.toLong() }.toTypedArray())
            out[key + "Running"] = (guildPrivate(c, pulse) as Pulse).isRunning
            if (key == "catapult") out["attack"] = (guildPrivate(c, "attack") as Enum<*>?)?.ordinal
        }
        val armours = JSONArray()
        for (n in npcs) if (n is AnimatedArmour) {
            armours.add(W.list(arrayOf(n.serial.toLong(), field(n, AnimatedArmour::class.java, "running"), n.attacking, n.isActive)))
        }
        out["armours"] = armours
        dialogue?.let { out["stage"] = it.getStage() }
        return out
    }

    private val inits = HashSet<String>()
    private fun named(name: String): String { inits.add(name); return name }
    private fun initialised(): Set<String> = inits
}
