"""Stand-ins for everything the unchanged quest framework reaches outside itself.

Each entry is one source file compiled next to the unchanged Quest, QuestRepository,
Quests, Requirement.kt, QuestTabUtils, Globals.kt, CommandSet, QuestCommandSet and
CooksAssistant. `/* ORIGINAL_* */` markers are filled with original text at
generation time (generate.py, `markers`). Every recorded call goes through
oracle.Support.emit, which also injects the failures of the sweep.
"""

ADAPTERS = {}

ADAPTERS['core/tools/Log.kt'] = '''package core.tools
// The original constants, verbatim.
/* ORIGINAL_LOG */
'''

ADAPTERS['core/plugin/Plugin.java'] = '''package core.plugin;
// The two abstract members of the original interface.
public interface Plugin<T> {
    Plugin<T> newInstance(T arg) throws Throwable;
    Object fireEvent(String identifier, Object... args);
}
'''

ADAPTERS['core/plugin/PluginType.java'] = '''package core.plugin;
public enum PluginType { ACTION, DIALOGUE, ACTIVITY, LOGIN, QUEST }
'''

ADAPTERS['core/plugin/PluginManifest.java'] = '''package core.plugin;
import java.lang.annotation.*;
@Retention(RetentionPolicy.RUNTIME)
public @interface PluginManifest { PluginType type() default PluginType.ACTION; String name() default ""; }
'''

ADAPTERS['core/plugin/Initializable.java'] = '''package core.plugin;
import java.lang.annotation.*;
@Retention(RetentionPolicy.RUNTIME)
public @interface Initializable {}
'''

ADAPTERS['core/game/component/CloseEvent.java'] = '''package core.game.component;
import core.game.node.entity.player.Player;
public interface CloseEvent { boolean close(Player player, Component c); }
'''

ADAPTERS['core/game/component/Component.java'] = '''package core.game.component;
// The id and the close event; the definition lookup of the original constructor reads nothing the framework sees.
public class Component {
    protected int id;
    protected CloseEvent closeEvent;
    public Component(int id) { this.id = id; }
    public int getId() { return id; }
    public CloseEvent getCloseEvent() { return closeEvent; }
    public Component setCloseEvent(CloseEvent closeEvent) { this.closeEvent = closeEvent; return this; }
}
'''

ADAPTERS['core/game/node/entity/Entity.java'] = '''package core.game.node.entity;
// Attribute reads and removals are recorded and answered from the case.
public class Entity {
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        oracle.Support.emit("attribute", key, fail);
        return (T) oracle.Support.attribute(key, fail);
    }
    public void removeAttribute(String key) { oracle.Support.emit("remove_attribute", key); }
    // Entity.hook/unhook (LostCity's DramenTreeHook): recorded with the event class and the hook's class.
    public void hook(Class<?> event, core.game.event.EventHook hook) {
        oracle.Support.emit("hook", event.getSimpleName(), hook.getClass().getName());
    }
    public void unhook(core.game.event.EventHook<?> hook) { oracle.Support.emit("unhook", hook.getClass().getName()); }
    // Only DramenTreeHook's body (never run here) sets an attribute.
    public void setAttribute(String key, Object value) { throw new IllegalStateException("Entity.setAttribute is not modelled"); }
}
'''

ADAPTERS['core/game/container/Container.java'] = '''package core.game.container;
// The inventory: contains is recorded and answered from the case; add(item, player) (the add, or the item dropped
// for the player) is one recorded call answered by the case's "room" (default true).
public class Container {
    // The bank and the equipment (LostCity's journal, through Player.hasItem) record bank_contains and
    // equipment_contains, answered from the case's "bank" and "equipment".
    private final String kind;
    public Container() { this("inventory"); }
    public Container(String kind) { this.kind = kind; }
    public boolean contains(int id, int amount) {
        if (kind.equals("bank")) {
            oracle.Support.emit("bank_contains", id, amount);
            return oracle.Support.held("bank", id) >= amount;
        }
        if (kind.equals("equipment")) {
            oracle.Support.emit("equipment_contains", id, amount);
            return oracle.Support.held("equipment", id) >= amount;
        }
        oracle.Support.emit("inventory_contains", id, amount);
        return oracle.Support.amount(id) >= amount;
    }
    // The original body.
    /* ORIGINAL_CONTAINS_ITEM */
    public boolean add(core.game.node.item.Item item, core.game.node.entity.player.Player player) {
        oracle.Support.emit("inventory_add", item.getId(), item.getAmount());
        return oracle.Support.room();
    }
    // add(item): add(item, true, -1), answered by the case's "room"; nothing is dropped.
    public boolean add(core.game.node.item.Item item) {
        oracle.Support.emit("inventory_add_item", item.getId(), item.getAmount());
        return oracle.Support.room();
    }
}
'''

ADAPTERS['core/game/node/entity/impl/GameAttributes.java'] = '''package core.game.node.entity.impl;
// The GameAttributes object (player.getGameAttributes()): its reads and removals are recorded under their own names
// (Entity's removeAttribute also dispatches an event; this one does not) and answered from the case's attributes. A
// whole number of the case is an Integer, as the original stores one.
public class GameAttributes {
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        oracle.Support.emit("game_attribute", key, fail);
        Object v = oracle.Support.attribute(key, fail);
        if (v instanceof Long) v = ((Long) v).intValue();
        return (T) v;
    }
    public void removeAttribute(String key) { oracle.Support.emit("game_remove_attribute", key); }
}
'''

ADAPTERS['core/game/node/item/GroundItemManager.java'] = '''package core.game.node.item;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
// create(item, location, player) is recorded with the item, the location and nothing else (the player is the case's).
public class GroundItemManager {
    public static Object create(Item item, Location location, Player player) {
        oracle.Support.emit("ground_create", item.getId(), item.getAmount(), java.util.Arrays.asList(location.getX(), location.getY(), location.getZ()));
        return null;
    }
}
'''

ADAPTERS['core/game/node/item/Item.java'] = '''package core.game.node.item;
// The id and the amount.
public class Item {
    private final int id, amount;
    public Item(int id) { this(id, 1); }
    public Item(int id, int amount) { this.id = id; this.amount = amount; }
    public int getId() { return id; }
    public int getAmount() { return amount; }
}
'''

ADAPTERS['core/game/node/entity/skill/Skills.java'] = '''package core.game.node.entity.skill;
// The original constants and SKILL_NAME, verbatim; addExperience is recorded.
public class Skills {
    /* ORIGINAL_SKILL_CONSTANTS */
    /* ORIGINAL_SKILL_NAME */
    public void addExperience(int slot, double experience) { oracle.Support.emit("add_experience", slot, experience); }
    public int getLevel(int slot) { oracle.Support.emit("skill_level", slot); return oracle.Support.dynamic(slot); }
    public int getStaticLevel(int slot) { oracle.Support.emit("static_level", slot); return oracle.Support.level(slot); }
    // The original body.
    /* ORIGINAL_HAS_LEVEL */
}
'''

ADAPTERS['core/game/node/entity/player/link/PacketDispatch.java'] = '''package core.game.node.entity.player.link;
import java.util.Arrays;
// Packets are recorded.
public class PacketDispatch {
    public void sendString(String string, int interfaceId, int lineId) { oracle.Support.emit("string", string, interfaceId, lineId); }
    public void sendMessage(String message) { oracle.Support.emit("packet_message", message); }
    public void sendRunScript(int id, String string, Object... objects) { oracle.Support.emit("run_script", id, string, Arrays.asList(objects)); }
    public void sendItemZoomOnInterface(int itemId, int zoom, int interfaceId, int childId) { oracle.Support.emit("item_zoom", itemId, zoom, interfaceId, childId); }
}
'''

ADAPTERS['core/game/node/entity/player/link/InterfaceManager.java'] = '''package core.game.node.entity.player.link;
import core.game.component.Component;
// open is recorded; the component's close event is kept for the case's close_reward.
public class InterfaceManager {
    public Component open(Component component) {
        oracle.Support.emit("open_component", component.getId(), component.getCloseEvent() != null);
        oracle.Support.opened(component);
        return component;
    }
    public void openInfoBars() { oracle.Support.emit("open_info_bars"); }
    public void closeChatbox() { oracle.Support.emit("close_chatbox"); }
}
'''

ADAPTERS['core/game/node/entity/player/Player.java'] = '''package core.game.node.entity.player;
import core.game.container.Container;
import core.game.node.entity.player.link.InterfaceManager;
import core.game.node.entity.player.link.PacketDispatch;
import core.game.node.entity.player.link.quest.QuestRepository;
import core.game.node.entity.skill.Skills;
// A player of the case. Its QuestRepository is the unchanged class; names are plain reads.
public class Player extends core.game.node.entity.Entity {
    private final String name;
    public QuestRepository questRepository;
    private final PacketDispatch packetDispatch = new PacketDispatch();
    private final InterfaceManager interfaceManager = new InterfaceManager();
    private final Skills skills = new Skills();
    private final Container inventory = new Container();
    private final Container bank = new Container("bank");
    private final Container equipment = new Container("equipment");
    private final core.game.node.entity.impl.GameAttributes gameAttributes = new core.game.node.entity.impl.GameAttributes();
    public Player(String name) { this.name = name; }
    public core.game.node.entity.impl.GameAttributes getGameAttributes() { return gameAttributes; }
    public QuestRepository getQuestRepository() { return questRepository; }
    public PacketDispatch getPacketDispatch() { return packetDispatch; }
    public InterfaceManager getInterfaceManager() { return interfaceManager; }
    public Skills getSkills() { return skills; }
    public Container getInventory() { return inventory; }
    public Container getBank() { return bank; }
    public Container getEquipment() { return equipment; }
    // The original body.
    /* ORIGINAL_HAS_ITEM */
    public String getName() { return name; }
    public String getUsername() { return name; }
    public void sendMessage(String message) { oracle.Support.emit("player_message", message); }
    public core.game.world.map.Location getLocation() { oracle.Support.emit("location"); return oracle.Support.location(); }
}
'''

ADAPTERS['core/game/world/map/Location.java'] = '''package core.game.world.map;
// The coordinates.
public class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
}
'''

ADAPTERS['core/game/node/entity/npc/NPC.java'] = '''package core.game.node.entity.npc;
import core.game.world.map.Location;
// NPC.create is recorded with the id and the location; the NPC is its id.
public class NPC extends core.game.node.entity.Entity {
    private final int id;
    private NPC(int id) { this.id = id; }
    public static NPC create(int id, Location location) {
        oracle.Support.emit("npc_create", id, java.util.Arrays.asList(location.getX(), location.getY(), location.getZ()));
        return new NPC(id);
    }
    public int getId() { return id; }
}
'''

ADAPTERS['core/game/interaction/Script.kt'] = '''package core.game.interaction
// The original enum, verbatim.
/* ORIGINAL_QUEUE_STRENGTH */
'''

ADAPTERS['core/game/world/repository/Repository.java'] = '''package core.game.world.repository;
import core.game.node.entity.player.Player;
// The name lookup is recorded and answered from the case's online players.
public final class Repository {
    public static Player getPlayerByName(String name) {
        oracle.Support.emit("player_by_name", name);
        return oracle.Support.online(name);
    }
}
'''

ADAPTERS['core/game/system/command/Privilege.kt'] = '''package core.game.system.command
enum class Privilege { STANDARD, MODERATOR, ADMIN }
'''

ADAPTERS['core/game/system/command/Command.kt'] = '''package core.game.system.command
import core.game.node.entity.player.Player
// What CommandSet.define builds; the harness runs the handle.
class Command(val name: String, val privilege: Privilege, val usage: String, val description: String, val handle: (Player, Array<String>) -> Unit)
'''

ADAPTERS['core/game/system/command/CommandMapping.kt'] = '''package core.game.system.command
// The registered commands, in registration order.
object CommandMapping {
    @JvmField val commands = ArrayList<Command>()
    fun register(command: Command) { commands.add(command) }
}
'''

ADAPTERS['core/api/ContentAPI.kt'] = '''package core.api
import content.data.Quests
import core.game.component.Component
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.node.entity.player.link.quest.Quest
import core.game.node.entity.player.link.quest.QuestRepository
import core.game.requirement.*
import core.tools.Log
import kotlin.math.max
import kotlin.math.min
// The quest functions are original text; every other function the framework reaches is recorded.
/* ORIGINAL_CONTENT_API */

@JvmOverloads
fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) {
    oracle.Support.emit("varp", varpIndex, value, save)
}

@JvmOverloads
fun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) {
    oracle.Support.emit("varbit", varbitId, value, save)
}

fun playJingle(player: Player, jingleId: Int) {
    oracle.Support.emit("jingle", jingleId)
}

fun log(origin: Class<*>, type: Log, message: String) {
    oracle.Support.emit("log", origin.getName(), type.name, message)
}

fun getVarp(player: Player, varpIndex: Int): Int {
    oracle.Support.emit("get_varp", varpIndex)
    return oracle.Support.varp(varpIndex)
}

fun getStatLevel(entity: Entity, skill: Int): Int {
    oracle.Support.emit("stat_level", skill)
    return oracle.Support.level(skill)
}

fun sendMessage(player: Player, message: String) {
    oracle.Support.emit("api_message", message)
}

fun openInterface(player: Player, id: Int) {
    oracle.Support.emit("open_interface", id)
}

fun closeInterface(player: Player) {
    oracle.Support.emit("close_interface")
}

fun setInterfaceText(player: Player, string: String, iface: Int, child: Int) {
    oracle.Support.emit("interface_text", string, iface, child)
}

// queueScript is recorded and its script kept for the case's run_queued; stopExecuting answers true (the queued
// scripts here are not persistent); openDialogue is recorded with its arguments.
fun queueScript(entity: Entity, delay: Int = 1, strength: core.game.interaction.QueueStrength = core.game.interaction.QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    oracle.Support.emit("queue_script", delay, strength.name, persist)
    oracle.Support.queued(script)
}

fun stopExecuting(entity: Entity): Boolean {
    oracle.Support.emit("stop_executing")
    return true
}

// LostCity imports it and never calls it.
fun clearScripts(entity: Entity): Boolean { throw IllegalStateException("clearScripts is not modelled") }

fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {
    oracle.Support.emit("open_dialogue", dialogue, args.map { if (it is core.game.node.entity.npc.NPC) listOf("npc", it.id) else it })
}
'''

ADAPTERS['oracle/Scan.kt'] = '''package oracle
import core.game.node.entity.player.link.quest.Quest
import core.game.node.entity.player.link.quest.QuestRepository
import core.plugin.Plugin
import core.plugin.PluginType
// ClassScanner's QUEST branch (original text) inside its catch of Throwable, which prints the trace.
fun scanQuest(plugin: Plugin<Any?>) {
    try {
        when (PluginType.QUEST) {
            /* ORIGINAL_SCAN_QUEST */
            else -> {}
        }
    } catch (e: Throwable) {
        Support.emit("print_stack_trace", Support.error(e))
    }
}
'''

ADAPTERS['oracle/CaseQuest.java'] = '''package oracle;
import content.data.Quests;
import core.game.component.Component;
import core.game.node.entity.player.Player;
import core.game.node.entity.player.link.quest.Quest;
import java.util.List;
import java.util.Map;
// A quest of the case. Each member the case marks overridden is recorded and answered from the case;
// the others are the base class's.
public class CaseQuest extends Quest {
    private final Map spec;
    public CaseQuest(Quests quest, int index, int buttonId, int points, int[] configs, Map spec) {
        super(quest, index, buttonId, points, configs);
        this.spec = spec;
    }
    private boolean overrides(String member) { return spec.containsKey(member); }
    @Override public Quest newInstance(Object object) {
        if (overrides("newInstance")) {
            Support.emit("new_instance", getQuest().name());
            throw new IllegalStateException((String) spec.get("newInstance"));
        }
        return this;
    }
    @Override public int[] getConfig(Player player, int stage) {
        if (!overrides("getConfig")) return super.getConfig(player, stage);
        Support.emit("custom_config", getQuest().name(), stage);
        List values = (List) spec.get("getConfig");
        int[] out = new int[values.size()];
        for (int i = 0; i < out.length; i++) out[i] = ((Number) values.get(i)).intValue();
        return out;
    }
    @Override public void updateVarps(Player player) {
        if (overrides("updateVarps")) Support.emit("update_varps", getQuest().name());
    }
    @Override public boolean hasRequirements(Player player) {
        if (!overrides("hasRequirements")) return super.hasRequirements(player);
        Support.emit("has_requirements", getQuest().name());
        return Boolean.TRUE.equals(spec.get("hasRequirements"));
    }
    @Override public void reset(Player player) {
        if (overrides("reset")) Support.emit("reset", getQuest().name());
    }
    @Override public void questCloseEvent(Player player, Component component) {
        if (overrides("questCloseEvent")) Support.emit("close_event", getQuest().name(), component.getId());
    }
}
'''


# LostCity (content/region/misthalin/lumbridge/quest/lostcity/LostCity.kt): its journal, finish, setStage and login are
# recorded; what only DramenTreeHook's body reaches (never run here: no InteractionEvent is dispatched) throws.
ADAPTERS['core/game/event/Event.kt'] = '''package core.game.event
interface Event
'''

ADAPTERS['core/game/event/EventHook.kt'] = '''package core.game.event
import core.game.node.entity.Entity
interface EventHook <T: Event> {
    fun process(entity: Entity, event: T)
}
'''

ADAPTERS['core/game/event/Events.kt'] = '''package core.game.event
import core.game.node.Node
// The event LostCity hooks, as the original declares it.
data class InteractionEvent(val target: Node, val option: String) : Event
'''

ADAPTERS['core/api/Event.kt'] = '''package core.api
import core.game.event.*
// The member LostCity reads.
object Event {
    @JvmStatic val Interacted = InteractionEvent::class.java
}
'''

ADAPTERS['core/api/LoginListener.kt'] = '''package core.api
import core.game.node.entity.player.Player
interface LoginListener {
    fun login(player: Player)
}
'''

ADAPTERS['core/game/node/Node.java'] = '''package core.game.node;
// An interaction's target (only the hook's body reads it).
public class Node {
    public int getId() { throw new IllegalStateException("Node.getId is not modelled"); }
}
'''

ADAPTERS['content/region/misthalin/lumbridge/quest/lostcity/TreeSpiritNPC.java'] = (
    'package content.region.misthalin.lumbridge.quest.lostcity;\n'
    '// Made by DramenTreeHook (never run here).\n'
    'public class TreeSpiritNPC extends core.game.node.entity.Entity {\n'
    '    public TreeSpiritNPC(int id, core.game.world.map.Location location) { throw new IllegalStateException("TreeSpiritNPC is not modelled"); }\n'
    '    public core.game.node.entity.player.Player getTarget() { return null; }\n'
    '    public void setTarget(core.game.node.entity.player.Player target) {}\n'
    '    public void init() {}\n'
    '    public void attack(Object target) {}\n'
    '    public void sendChat(String text) {}\n'
    '}\n')
