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
// Attribute reads and removals are recorded and answered from the case (a whole number of the case is an Integer, as
// the original stores one, or a Long for a Long default: TearsOfGuthix's saved date).
public class Entity {
    @SuppressWarnings("unchecked")
    public <T> T getAttribute(String key, T fail) {
        oracle.Support.emit("attribute", key, fail);
        Object v = oracle.Support.attribute(key, fail);
        if (v instanceof Long && !(fail instanceof Long)) v = ((Long) v).intValue();
        else if (v instanceof Integer && fail instanceof Long) v = Long.valueOf((Integer) v);
        return (T) v;
    }
    public void removeAttribute(String key) { oracle.Support.emit("remove_attribute", key); }
    // getAttributes() (PiratesTreasure's journal): only containsKey is reached; it is recorded and answered from the
    // case's attributes.
    @SuppressWarnings("serial")
    public java.util.Map<String, Object> getAttributes() {
        return new java.util.HashMap<String, Object>() {
            @Override public boolean containsKey(Object key) {
                oracle.Support.emit("attributes_contains_key", key);
                return oracle.Support.attribute((String) key, null) != null;
            }
        };
    }
    // Entity.hook/unhook (DragonSlayer's event hooks and LostCity's DramenTreeHook): recorded with the event class and the hook's class.
    public <T extends core.game.event.Event> void hook(Class<T> event, core.game.event.EventHook<T> hook) {
        oracle.Support.emit("hook", event.getSimpleName(), hook.getClass().getName());
    }
    public void unhook(core.game.event.EventHook<?> hook) { oracle.Support.emit("unhook", hook.getClass().getName()); }
    public String getName() { throw new IllegalStateException("Entity.getName is not modelled"); }
    // A Boolean value (HeroesQuest.reset's ShieldofArrav.swapGang) is recorded with its key as given; DramenTreeHook's
    // body (never run here) sets no other.
    public void setAttribute(String key, Object value) {
        if (!(value instanceof Boolean) && !(value instanceof Integer)) throw new IllegalStateException("Entity.setAttribute is not modelled");
        oracle.Support.emit("set_attribute", key, value);
    }
}
'''

ADAPTERS['core/game/container/Container.java'] = '''package core.game.container;
// The inventory: contains is recorded and answered from the case; add(item, player) (the add, or the item dropped
// for the player) is one recorded call answered by the case's "room" (default true).
public class Container {
    // The bank and the equipment (DragonSlayer's journal; LostCity's, through Player.hasItem) record bank_contains and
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
    // getAmount(id) (amountInInventory: SheepShearer's journal) is recorded and answered from the case.
    public int getAmount(int id) {
        oracle.Support.emit("inventory_amount", id);
        return oracle.Support.amount(id);
    }
    // The original body.
    /* ORIGINAL_CONTAINS_ITEM */
    /* ORIGINAL_CONTAIN_ITEMS */
    public boolean add(core.game.node.item.Item item, core.game.node.entity.player.Player player) {
        oracle.Support.emit("inventory_add", item.getId(), item.getAmount());
        return oracle.Support.room();
    }
    // add(item): add(item, true, -1) (PriestInPeril's and PrinceAliRescue's rewards), answered by the case's "room";
    // nothing is dropped.
    public boolean add(core.game.node.item.Item item) {
        oracle.Support.emit("inventory_add_item", item.getId(), item.getAmount());
        return oracle.Support.room();
    }
    // freeSlots() (DemonSlayer's CaptainRovinDialogue; never reached here).
    public int freeSlots() { throw new IllegalStateException("Container.freeSlots is not modelled"); }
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
// create(item, player) (PrinceAliRescue) is recorded with the item; create(item, location, player) (PriestInPeril)
// with the item, the location and nothing else (the player is the case's). The ground item itself is not modelled.
public class GroundItemManager {
    public static Object create(Item item, Player player) {
        oracle.Support.emit("ground_create", item.getId(), item.getAmount());
        return null;
    }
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
    public int[] getStaticLevels() { oracle.Support.emit("static_levels"); int[] l = new int[24]; for (int i = 0; i < 24; i++) l[i] = oracle.Support.level(i); return l; }
    // TearsOfGuthix's xpLeft: recorded and answered from the case's "totalXp".
    public int getTotalXp() { oracle.Support.emit("total_xp"); return oracle.Support.totalXp(); }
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
    public void sendSceneryAnimation(core.game.node.scenery.Scenery scenery, core.game.world.update.flag.context.Animation animation) { throw new IllegalStateException("sendSceneryAnimation is not modelled"); }
    public void sendItemZoomOnInterface(int itemId, int amount, int zoom, int interfaceId, int childId) { oracle.Support.emit("item_zoom_amount", itemId, amount, zoom, interfaceId, childId); }
    public void sendModelOnInterface(int model, int interfaceId, int childId, int zoom) { oracle.Support.emit("model", model, interfaceId, childId, zoom); }
    public void sendAngleOnInterface(int interfaceId, int childId, int zoom, int pitch, int yaw) { oracle.Support.emit("angle", interfaceId, childId, zoom, pitch, yaw); }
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
    private final core.game.node.entity.player.link.SavedData savedData = new core.game.node.entity.player.link.SavedData();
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
    public core.game.node.entity.player.link.SavedData getSavedData() { return savedData; }
    private final content.global.skill.summoning.familiar.FamiliarManager familiarManager = new content.global.skill.summoning.familiar.FamiliarManager();
    public content.global.skill.summoning.familiar.FamiliarManager getFamiliarManager() { return familiarManager; }
    public void faceLocation(core.game.world.map.Location location) { throw new IllegalStateException("faceLocation is not modelled"); }
    @Override public String getName() { return name; }
    public String getUsername() { return name; }
    public void sendMessage(String message) { oracle.Support.emit("player_message", message); }
    // unlock() (ErnestTheChicken's finish).
    public void unlock() { oracle.Support.emit("unlock"); }
    public core.game.world.map.Location getLocation() { oracle.Support.emit("location"); return oracle.Support.location(); }
    // getProperties() (FightArena's journal reads its combatLevel).
    private final core.game.node.entity.impl.Properties properties = new core.game.node.entity.impl.Properties();
    public core.game.node.entity.impl.Properties getProperties() { return properties; }
}
'''

ADAPTERS['core/game/world/map/Location.java'] = '''package core.game.world.map;
// The coordinates.
public class Location {
    private final int x, y, z;
    public Location(int x, int y, int z) { this.x = x; this.y = y; this.z = z; }
    public static Location create(int x, int y, int z) { return new Location(x, y, z); }
    public int getX() { return x; }
    public int getY() { return y; }
    public int getZ() { return z; }
}
'''

ADAPTERS['core/game/node/entity/npc/NPC.java'] = '''package core.game.node.entity.npc;
import core.game.world.map.Location;
// NPC.create is recorded with the id and the location; the NPC is its id. The public constructor (SheepHerder's
// Farmer Brumty and, through super, its HerderSheepNPCs) is recorded as npc_new with the class, the id and the
// location; setWalks, setRespawn, init and setDirection are recorded with the id.
public class NPC extends core.game.node.entity.Entity {
    private final int id;
    private NPC(int id) { this.id = id; }
    // AbstractNPC's (compile-only; ErnestTheChicken's nested NPCs pass no location): not recorded.
    protected NPC(int id, Location location, boolean unrecorded) { this.id = id; }
    public NPC(int id, Location location) {
        this.id = id;
        oracle.Support.emit("npc_new", getClass().getName(), id, java.util.Arrays.asList(location.getX(), location.getY(), location.getZ()));
    }
    public static NPC create(int id, Location location) {
        oracle.Support.emit("npc_create", id, java.util.Arrays.asList(location.getX(), location.getY(), location.getZ()));
        return new NPC(id);
    }
    public int getId() { return id; }
    public void setWalks(boolean walks) { oracle.Support.emit("npc_walks", id, walks); }
    public void setRespawn(boolean respawn) { oracle.Support.emit("npc_respawn", id, respawn); }
    public void init() { oracle.Support.emit("npc_init", id); }
    public void setDirection(core.game.world.map.Direction direction) { oracle.Support.emit("npc_direction", id, direction.name()); }
}
'''

# ErnestTheChicken's nested ErnestNPC and ErnestChickenNPC (defined by its newInstance, recorded by definePlugins;
# their isHidden is the npc-classes corpus's): compile-only.
ADAPTERS['core/game/node/entity/npc/AbstractNPC.java'] = '''package core.game.node.entity.npc;
import core.game.world.map.Location;
public abstract class AbstractNPC extends NPC implements core.plugin.Plugin<Object> {
    public AbstractNPC(int id, Location location, boolean autowalk) { super(id, location, true); }
    public abstract AbstractNPC construct(int id, Location location, Object... objects);
    public abstract int[] getIds();
    public boolean isHidden(core.game.node.entity.player.Player player) { throw new IllegalStateException("AbstractNPC.isHidden is not modelled"); }
    public void clear() { throw new IllegalStateException("AbstractNPC.clear is not modelled"); }
    public core.plugin.Plugin<Object> newInstance(Object arg) { throw new IllegalStateException("AbstractNPC.newInstance is not modelled"); }
    public Object fireEvent(String identifier, Object... args) { throw new IllegalStateException("AbstractNPC.fireEvent is not modelled"); }
}
'''

ADAPTERS['core/plugin/ClassScanner.java'] = '''package core.plugin;
// definePlugins' loop is the original's; each definePlugin (a registration) is recorded with the plugin's class.
public final class ClassScanner {
    public static void definePlugins(Plugin<?>... plugins) {
        int pluginsLength = plugins.length;
        for (int i = 0; i < pluginsLength; i++) {
            Plugin<?> p = plugins[i];
            definePlugin(p);
        }
    }
    public static void definePlugin(Plugin<?> plugin) { oracle.Support.emit("define_plugin", plugin.getClass().getName()); }
}
'''

ADAPTERS['content/region/desert/alkharid/quest/princealirescue/LadyKeliDialogue.java'] = '''package content.region.desert.alkharid.quest.princealirescue;
// Compile-only: the plugin PrinceAliRescue.newInstance defines (its own port; only its class is read here).
public class LadyKeliDialogue implements core.plugin.Plugin<Object> {
    public core.plugin.Plugin<Object> newInstance(Object arg) { return this; }
    public Object fireEvent(String identifier, Object... args) { return null; }
}
'''

ADAPTERS['content/region/desert/alkharid/quest/princealirescue/LadyKeliNPC.java'] = '''package content.region.desert.alkharid.quest.princealirescue;
// Compile-only: the plugin PrinceAliRescue.newInstance defines (its own port; only its class is read here).
public class LadyKeliNPC implements core.plugin.Plugin<Object> {
    public core.plugin.Plugin<Object> newInstance(Object arg) { return this; }
    public Object fireEvent(String identifier, Object... args) { return null; }
}
'''

ADAPTERS['content/region/desert/alkharid/quest/princealirescue/PrinceAliRescuePlugin.java'] = '''package content.region.desert.alkharid.quest.princealirescue;
// Compile-only: the plugin PrinceAliRescue.newInstance defines (its own port; only its class is read here).
public class PrinceAliRescuePlugin implements core.plugin.Plugin<Object> {
    public core.plugin.Plugin<Object> newInstance(Object arg) { return this; }
    public Object fireEvent(String identifier, Object... args) { return null; }
}
'''

ADAPTERS['content/region/desert/alkharid/quest/princealirescue/WigDyePlugin.java'] = '''package content.region.desert.alkharid.quest.princealirescue;
// Compile-only: the plugin PrinceAliRescue.newInstance defines (its own port; only its class is read here).
public class WigDyePlugin implements core.plugin.Plugin<Object> {
    public core.plugin.Plugin<Object> newInstance(Object arg) { return this; }
    public Object fireEvent(String identifier, Object... args) { return null; }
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

// HorrorFromTheDeep's journal: recorded with the id, answered from the case's "varbits" (0 when unset).
fun getVarbit(player: Player, varbitId: Int): Int {
    oracle.Support.emit("get_varbit", varbitId)
    return oracle.Support.varbit(varbitId)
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

// addItemOrBank (GertrudesCat's kitten beside a familiar) is recorded with the id and the amount.
fun addItemOrBank(player: Player, id: Int, amount: Int = 1) {
    oracle.Support.emit("add_item_or_bank", id, amount)
}
// addItemOrDrop (DeathPlateau's claws, PlagueCity's scroll) is recorded with the id and the amount.
fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) {
    oracle.Support.emit("add_item_or_drop", id, amount)
}
// TrollStronghold's journal: recorded with the id and the amount, answered from the case's "bank" and "bankSecondary".
fun inBank(player: Player, id: Int, amount: Int = 1): Boolean {
    oracle.Support.emit("in_bank", id, amount)
    return oracle.Support.held("bank", id) + oracle.Support.held("bankSecondary", id) >= amount
}
// DesertTreasure's updateVarps: recorded with the id and the amount, answered from the case's "equipment".
fun inEquipment(player: Player, id: Int, amount: Int = 1): Boolean {
    oracle.Support.emit("in_equipment", id, amount)
    return oracle.Support.held("equipment", id) >= amount
}
// FamilyCrest's finish: the inventory's add(item) (recorded "inventory_add_item", answered by the case's "room").
@JvmOverloads
fun addItem(player: Player, id: Int, amount: Int = 1): Boolean {
    return player.inventory.add(core.game.node.item.Item(id, amount))
}
// LostCity imports it and never calls it.
// getItemFromEquipment (TearsOfGuthix's isHandsFree, JunaDialogue's; no quest member reaches it): compile-only.
fun getItemFromEquipment(player: Player, slot: EquipmentSlot): core.game.node.item.Item? { throw IllegalStateException("getItemFromEquipment is not modelled") }
// removeItem (SheepShearer's deliverBallsOfWool, the dialogue's; no quest member reaches it): compile-only.
fun removeItem(player: Player, item: Any): Boolean { throw IllegalStateException("removeItem is not modelled") }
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
# DragonSlayer (content/region/misthalin/varrock/quest/dragonslayer/DragonSlayer.kt): what its journal, finish, setStage
# and login reach is recorded; what only handleMagicDoor and the hooks' bodies reach (never run here) throws.
ADAPTERS['core/game/node/entity/player/link/SavedData.java'] = '''package core.game.node.entity.player.link;
// getQuestData() is the saved quest data.
public class SavedData {
    private final QuestData questData = new QuestData();
    public QuestData getQuestData() { return questData; }
}
'''

ADAPTERS['core/game/node/entity/player/link/QuestData.java'] = '''package core.game.node.entity.player.link;
// Dragon Slayer's saved attributes: getDragonSlayerAttribute is recorded and answered from the case's "dsAttributes".
public class QuestData {
    public boolean getDragonSlayerAttribute(String key) {
        oracle.Support.emit("ds_attribute", key);
        return oracle.Support.dsAttribute(key);
    }
    public boolean getDragonSlayerItem(String key) { throw new IllegalStateException("getDragonSlayerItem is not modelled"); }
}
'''

ADAPTERS['core/game/event/Event.kt'] = '''package core.game.event
interface Event
'''

ADAPTERS['core/game/event/Events.kt'] = '''package core.game.event
import core.game.node.Node
// The events DragonSlayer and LostCity hook (their members as the hooks read them).
data class PickUpEvent(val itemId: Int) : Event
data class SpellCastEvent(val spellId: Int, val target: Node? = null) : Event
data class InteractionEvent(val target: Node, val option: String) : Event
'''

ADAPTERS['core/game/event/EventHook.kt'] = '''package core.game.event
import core.game.node.entity.Entity
interface EventHook <T: Event> {
    fun process(entity: Entity, event: T)
}
'''

ADAPTERS['core/api/Event.kt'] = '''package core.api
import core.game.event.*
// The members DragonSlayer and LostCity read.
object Event {
    @JvmStatic val PickedUp = PickUpEvent::class.java
    @JvmStatic val SpellCast = SpellCastEvent::class.java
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
// A spell's or an interaction's target (only the hooks' bodies read it).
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

ADAPTERS['core/integrations/discord/Discord.kt'] = '''package core.integrations.discord
// Only the hooks' bodies reach it.
class Discord {
    companion object {
        @JvmStatic fun sendToOpenRSC(player: String, type: String) { throw IllegalStateException("Discord is not modelled") }
    }
}
'''

ADAPTERS['content/global/skill/agility/AgilityHandler.java'] = '''package content.global.skill.agility;
import core.game.node.entity.player.Player;
import core.game.world.map.Location;
import core.game.world.update.flag.context.Animation;
// Only handleMagicDoor's pulse reaches it.
public class AgilityHandler {
    public static void walk(Player player, int courseIndex, Location start, Location end, Animation animation, double experience, String message) {
        throw new IllegalStateException("AgilityHandler is not modelled");
    }
}
'''

ADAPTERS['core/game/system/task/Pulse.java'] = '''package core.game.system.task;
// Only handleMagicDoor builds one.
public abstract class Pulse {
    public Pulse(int delay, Object... checks) { throw new IllegalStateException("Pulse is not modelled"); }
    public abstract boolean pulse();
}
'''

ADAPTERS['core/game/world/GameWorld.kt'] = '''package core.game.world
import core.game.system.task.Pulse
// Only handleMagicDoor submits a pulse.
class PulseRunner { fun submit(pulse: Pulse) { throw IllegalStateException("Pulser is not modelled") } }
object GameWorld {
    @JvmStatic var Pulser = PulseRunner()
}
'''

ADAPTERS['core/game/world/map/RegionManager.kt'] = '''package core.game.world.map
import core.game.node.scenery.Scenery
// getObject (ImpCatcher's table; DragonSlayer's handleMagicDoor, which no case reaches) is recorded "scenery_at" with
// the location and answered from the case's "scenery" (an id; absent: null).
object RegionManager {
    @JvmStatic fun getObject(l: Location): Scenery? {
        oracle.Support.emit("scenery_at", java.util.Arrays.asList(l.getX(), l.getY(), l.getZ()))
        val id = oracle.Support.scenery() ?: return null
        return Scenery(id, l)
    }
}
'''

ADAPTERS['core/game/node/scenery/Scenery.java'] = '''package core.game.node.scenery;
// A scenery of the case: its id and location (RegionManager.getObject); transform(id) the same location with another id.
public class Scenery {
    private final int id;
    private final core.game.world.map.Location location;
    public Scenery(int id, core.game.world.map.Location location) { this.id = id; this.location = location; }
    public int getId() { return id; }
    public core.game.world.map.Location getLocation() { return location; }
    public Scenery transform(int id) { return new Scenery(id, location); }
}
'''

ADAPTERS['core/game/node/scenery/SceneryBuilder.java'] = '''package core.game.node.scenery;
// replace(remove, construct, restoreTicks) (ImpCatcher's table) is recorded "scenery_replace" with the removed id, the
// location, the new id and the ticks; true.
public class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct, int restoreTicks) {
        core.game.world.map.Location l = remove.getLocation();
        oracle.Support.emit("scenery_replace", remove.getId(), java.util.Arrays.asList(l.getX(), l.getY(), l.getZ()), construct.getId(), restoreTicks);
        return true;
    }
}
'''

ADAPTERS['core/game/world/update/flag/context/Animation.java'] = '''package core.game.world.update.flag.context;
public class Animation {
    public Animation(int id) { throw new IllegalStateException("Animation is not modelled"); }
}
'''

# The plugins DragonSlayer.newInstance defines (definePlugins records each class name; none is run here).
for _name in ['CrandorMapPlugin', 'DragonSlayerPlugin', 'DSMagicDoorPlugin', 'DragonSlayerCutscene', 'MazeDemonNPC', 'MazeGhostNPC',
              'MazeSkeletonNPC', 'MazeZombieNPC', 'MeldarMadNPC', 'WormbrainNPC', 'ZombieRatNPC', 'DSChestDialogue',
              'GuildmasterDialogue', 'ElvargNPC', 'WormbrainDialogue', 'OziachDialogue', 'NedDialogue']:
    ADAPTERS[f'content/region/misthalin/varrock/quest/dragonslayer/{_name}.java'] = (
        f'package content.region.misthalin.varrock.quest.dragonslayer;\n'
        f'// Defined by DragonSlayer.newInstance (recorded by definePlugins); never run here.\n'
        f'public class {_name} implements core.plugin.Plugin<Object> {{\n'
        f'    public core.plugin.Plugin<Object> newInstance(Object arg) {{ throw new IllegalStateException("{_name} is not modelled"); }}\n'
        f'    public Object fireEvent(String identifier, Object... args) {{ throw new IllegalStateException("{_name} is not modelled"); }}\n'
        f'}}\n')
# The plugins ShieldofArrav.newInstance defines (definePlugins records each class name; none is run here).
for _pkg, _name in [('quest.shieldofarrav', 'CertificatePlugin'), ('quest.shieldofarrav', 'CuratorHaigHalenDialogue'),
                    ('quest.shieldofarrav', 'JohnnyBeardNPC'), ('quest.shieldofarrav', 'JonnytheBeardPlugin'),
                    ('quest.shieldofarrav', 'KatrineDialogue'), ('dialogue', 'KingRoaldDialogue'),
                    ('quest.shieldofarrav', 'ReldoDialogue'), ('quest.shieldofarrav', 'ShieldArravPlugin'),
                    ('quest.shieldofarrav', 'StravenDialogue'), ('quest.shieldofarrav', 'WeaponsMasterDialogue')]:
    ADAPTERS[f'content/region/misthalin/varrock/{_pkg.replace(".", "/")}/{_name}.java'] = (
        f'package content.region.misthalin.varrock.{_pkg};\n'
        f'// Defined by ShieldofArrav.newInstance (recorded by definePlugins); never run here.\n'
        f'public class {_name} implements core.plugin.Plugin<Object> {{\n'
        f'    public core.plugin.Plugin<Object> newInstance(Object arg) {{ throw new IllegalStateException("{_name} is not modelled"); }}\n'
        f'    public Object fireEvent(String identifier, Object... args) {{ throw new IllegalStateException("{_name} is not modelled"); }}\n'
        f'}}\n')
ADAPTERS['content/region/asgarnia/portsarim/quest/piratestreasure/PiratesTreasurePlugin.java'] = (
    'package content.region.asgarnia.portsarim.quest.piratestreasure;\n'
    '// Defined by PiratesTreasure.newInstance (recorded by definePlugin); never run here.\n'
    'public class PiratesTreasurePlugin implements core.plugin.Plugin<Object> {\n'
    '    public core.plugin.Plugin<Object> newInstance(Object arg) { throw new IllegalStateException("PiratesTreasurePlugin is not modelled"); }\n'
    '    public Object fireEvent(String identifier, Object... args) { throw new IllegalStateException("PiratesTreasurePlugin is not modelled"); }\n'
    '}\n')
ADAPTERS['content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GDiplomacyCutscene.java'] = (
    'package content.region.asgarnia.goblinvillage.quest.goblindiplomacy;\n'
    '// Defined by GoblinDiplomacy.newInstance (recorded by definePlugins); never run here.\n'
    'public class GDiplomacyCutscene implements core.plugin.Plugin<Object> {\n'
    '    public core.plugin.Plugin<Object> newInstance(Object arg) { throw new IllegalStateException("GDiplomacyCutscene is not modelled"); }\n'
    '    public Object fireEvent(String identifier, Object... args) { throw new IllegalStateException("GDiplomacyCutscene is not modelled"); }\n'
    '}\n')
ADAPTERS['content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GoblinDiplomacyPlugin.java'] = (
    'package content.region.asgarnia.goblinvillage.quest.goblindiplomacy;\n'
    '// Defined by GoblinDiplomacy.newInstance (recorded by definePlugins); never run here.\n'
    'public class GoblinDiplomacyPlugin implements core.plugin.Plugin<Object> {\n'
    '    public core.plugin.Plugin<Object> newInstance(Object arg) { throw new IllegalStateException("GoblinDiplomacyPlugin is not modelled"); }\n'
    '    public Object fireEvent(String identifier, Object... args) { throw new IllegalStateException("GoblinDiplomacyPlugin is not modelled"); }\n'
    '}\n')
ADAPTERS['content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GrubfootDialogue.java'] = (
    'package content.region.asgarnia.goblinvillage.quest.goblindiplomacy;\n'
    '// Defined by GoblinDiplomacy.newInstance (recorded by definePlugins); never run here.\n'
    'public class GrubfootDialogue implements core.plugin.Plugin<Object> {\n'
    '    public core.plugin.Plugin<Object> newInstance(Object arg) { throw new IllegalStateException("GrubfootDialogue is not modelled"); }\n'
    '    public Object fireEvent(String identifier, Object... args) { throw new IllegalStateException("GrubfootDialogue is not modelled"); }\n'
    '}\n')
ADAPTERS['content/region/asgarnia/falador/quest/blackknightsfortress/BKCabbagePlugin.java'] = (
    'package content.region.asgarnia.falador.quest.blackknightsfortress;\n'
    '// Defined by BlackKnightsFortress.newInstance (recorded by definePlugins); never run here.\n'
    'public class BKCabbagePlugin implements core.plugin.Plugin<Object> {\n'
    '    public core.plugin.Plugin<Object> newInstance(Object arg) { throw new IllegalStateException("BKCabbagePlugin is not modelled"); }\n'
    '    public Object fireEvent(String identifier, Object... args) { throw new IllegalStateException("BKCabbagePlugin is not modelled"); }\n'
    '}\n')
ADAPTERS['content/region/asgarnia/falador/quest/blackknightsfortress/BKFortressPlugin.java'] = (
    'package content.region.asgarnia.falador.quest.blackknightsfortress;\n'
    '// Defined by BlackKnightsFortress.newInstance (recorded by definePlugins); never run here.\n'
    'public class BKFortressPlugin implements core.plugin.Plugin<Object> {\n'
    '    public core.plugin.Plugin<Object> newInstance(Object arg) { throw new IllegalStateException("BKFortressPlugin is not modelled"); }\n'
    '    public Object fireEvent(String identifier, Object... args) { throw new IllegalStateException("BKFortressPlugin is not modelled"); }\n'
    '}\n')
ADAPTERS['content/region/asgarnia/falador/quest/blackknightsfortress/SirAmikVarzeDialogue.java'] = (
    'package content.region.asgarnia.falador.quest.blackknightsfortress;\n'
    '// Defined by BlackKnightsFortress.newInstance (recorded by definePlugins); never run here.\n'
    'public class SirAmikVarzeDialogue implements core.plugin.Plugin<Object> {\n'
    '    public core.plugin.Plugin<Object> newInstance(Object arg) { throw new IllegalStateException("SirAmikVarzeDialogue is not modelled"); }\n'
    '    public Object fireEvent(String identifier, Object... args) { throw new IllegalStateException("SirAmikVarzeDialogue is not modelled"); }\n'
    '}\n')
ADAPTERS['content/region/misthalin/draynor/quest/anma/OldCronDialogue.java'] = (
    'package content.region.misthalin.draynor.quest.anma;\n'
    '// Defined by RestlessGhost.newInstance (recorded by definePlugin); never run here.\n'
    'public class OldCronDialogue implements core.plugin.Plugin<Object> {\n'
    '    public core.plugin.Plugin<Object> newInstance(Object arg) { throw new IllegalStateException("OldCronDialogue is not modelled"); }\n'
    '    public Object fireEvent(String identifier, Object... args) { throw new IllegalStateException("OldCronDialogue is not modelled"); }\n'
    '}\n')
ADAPTERS['content/region/misthalin/lumbridge/dialogue/DukeHoracioDialogue.java'] = (
    'package content.region.misthalin.lumbridge.dialogue;\n'
    '// Defined by DragonSlayer.newInstance (recorded by definePlugins); never run here.\n'
    'public class DukeHoracioDialogue implements core.plugin.Plugin<Object> {\n'
    '    public core.plugin.Plugin<Object> newInstance(Object arg) { throw new IllegalStateException("DukeHoracioDialogue is not modelled"); }\n'
    '    public Object fireEvent(String identifier, Object... args) { throw new IllegalStateException("DukeHoracioDialogue is not modelled"); }\n'
    '}\n')


# GertrudesCat (content/region/misthalin/varrock/quest/gertrude/GertrudesCat.java): its kitten is RandomFunction's
# random(1555, 1560), the original text over a recorded RANDOM.nextInt; the familiar manager's hasFamiliar is answered
# from the case and summon is recorded.
ADAPTERS['content/region/morytania/quest/naturespirit/NSUtils.kt'] = '''package content.region.morytania.quest.naturespirit
import core.api.*
import core.game.node.entity.player.Player
// NatureSpiritQuest's helpers: the three members its journal and finish call, as original text. No other member of
// the original NSUtils is reached by the quest class.
object NSUtils {
    /* ORIGINAL_NS_UTILS */
}
'''

ADAPTERS['core/tools/RandomFunction.java'] = '''package core.tools;
public class RandomFunction {
    public static final class Generator {
        public int nextInt(int bound) { oracle.Support.emit("random_next_int", bound); return oracle.Support.draw(); }
    }
    public static final Generator RANDOM = new Generator();
    // The original bodies.
    /* ORIGINAL_RANDOM_RANGE */
    /* ORIGINAL_RANDOM_MAX */
}
'''

ADAPTERS['content/global/skill/summoning/familiar/FamiliarManager.java'] = '''package content.global.skill.summoning.familiar;
// player.getFamiliarManager().
public class FamiliarManager {
    public boolean hasFamiliar() { oracle.Support.emit("has_familiar"); return oracle.Support.familiar(); }
    public void summon(core.game.node.item.Item item, boolean pet, boolean deleteItem) {
        oracle.Support.emit("summon", item.getId(), pet, deleteItem);
    }
}
'''

# DemonSlayer's nested CaptainRovinDialogue (defined by its newInstance, recorded by definePlugins; never opened here)
# compiles over a compile-only DialoguePlugin, DialogueInterpreter and FacialExpression.
ADAPTERS['core/game/dialogue/DialoguePlugin.java'] = '''package core.game.dialogue;
import core.game.node.entity.npc.NPC;
import core.game.node.entity.player.Player;
// Compile-only: the members DemonSlayer's CaptainRovinDialogue names (never opened here).
public abstract class DialoguePlugin implements core.plugin.Plugin<Player> {
    protected Player player;
    protected DialogueInterpreter interpreter;
    protected NPC npc;
    protected int stage;
    public DialoguePlugin() { }
    public DialoguePlugin(Player player) { this.player = player; }
    public DialoguePlugin newInstance(Player player) { throw new IllegalStateException("DialoguePlugin is not modelled"); }
    public Object fireEvent(String identifier, Object... args) { throw new IllegalStateException("DialoguePlugin is not modelled"); }
    public abstract boolean open(Object... args);
    public abstract boolean handle(int interfaceId, int buttonId);
    public abstract int[] getIds();
    public void end() { throw new IllegalStateException("DialoguePlugin is not modelled"); }
    public core.game.component.Component npc(String... messages) { throw new IllegalStateException("DialoguePlugin is not modelled"); }
    public core.game.component.Component player(String... messages) { throw new IllegalStateException("DialoguePlugin is not modelled"); }
}
'''
ADAPTERS['core/game/dialogue/DialogueInterpreter.java'] = '''package core.game.dialogue;
// Compile-only (CaptainRovinDialogue's calls; never reached here).
public class DialogueInterpreter {
    public core.game.component.Component sendDialogues(core.game.node.entity.Entity entity, FacialExpression expression, String... messages) { throw new IllegalStateException("DialogueInterpreter is not modelled"); }
    public core.game.component.Component sendOptions(Object title, String... options) { throw new IllegalStateException("DialogueInterpreter is not modelled"); }
    public core.game.component.Component sendItemMessage(int id, String... messages) { throw new IllegalStateException("DialogueInterpreter is not modelled"); }
}
'''
ADAPTERS['core/game/dialogue/FacialExpression.java'] = '''package core.game.dialogue;
// Compile-only (the one constant CaptainRovinDialogue names).
public enum FacialExpression { HALF_GUILTY }
'''
# The plugins DemonSlayer.newInstance defines besides its nested dialogue (recorded by definePlugins; never run here).
for _name in ['DemonSlayerPlugin', 'DSlayerDrainPlugin', 'DemonSlayerCutscene', 'WallyCutscenePlugin', 'GypsyArisDialogue',
              'SirPyrsinDialogue', 'TraibornDialogue']:
    ADAPTERS[f'content/region/misthalin/varrock/quest/demonslayer/{_name}.java'] = (
        f'package content.region.misthalin.varrock.quest.demonslayer;\n'
        f'// Defined by DemonSlayer.newInstance (recorded by definePlugins); never run here.\n'
        f'public class {_name} implements core.plugin.Plugin<Object> {{\n'
        f'    public core.plugin.Plugin<Object> newInstance(Object arg) {{ throw new IllegalStateException("{_name} is not modelled"); }}\n'
        f'    public Object fireEvent(String identifier, Object... args) {{ throw new IllegalStateException("{_name} is not modelled"); }}\n'
        f'}}\n')

ADAPTERS['core/game/node/entity/impl/Properties.java'] = '''package core.game.node.entity.impl;
// getCombatLevel() (FightArena's journal) is recorded and answered from the case's "combat" (default 3).
public class Properties {
    public int getCombatLevel() { oracle.Support.emit("combat_level"); return oracle.Support.combat(); }
}
'''
ADAPTERS['core/game/world/map/Direction.java'] = '''package core.game.world.map;
// The constants (SheepHerder's setDirection(NORTH) is recorded by name).
public enum Direction { NORTH_WEST, NORTH, NORTH_EAST, WEST, EAST, SOUTH_WEST, SOUTH, SOUTH_EAST }
'''
# SheepHerder's herder sheep: the constructor's super call only (its own body and its ticks are the live NPC's).
ADAPTERS['content/region/kandarin/ardougne/quest/sheepherder/HerderSheepNPC.java'] = '''package content.region.kandarin.ardougne.quest.sheepherder;
// Constructed and init by SheepHerder.newInstance (recorded through NPC); its body is not run here.
public class HerderSheepNPC extends core.game.node.entity.npc.NPC {
    public HerderSheepNPC(int id, core.game.world.map.Location location) { super(id, location); }
}
'''
# HazeelCultListeners' companion constants the quest class imports (original lines); fakeFinish is not reached.
ADAPTERS['content/region/kandarin/ardougne/quest/hazeelcult/HazeelCultListeners.kt'] = '''package content.region.kandarin.ardougne.quest.hazeelcult
class HazeelCultListeners {
    companion object {
        /* ORIGINAL_HAZEEL_CONSTANTS */
    }
}
'''
# The plugins MerlinCrystal.newInstance defines (recorded by definePlugins; never run here).
for _name in ['CrateCutscenePlugin', 'MerlinCrystalPlugin', 'BeggarDialogue', 'CandleMakerDialogue', 'KingArthurDialogue',
              'MerlinCrystalOptionPlugin', 'SirKayDialogue', 'SirLancelotDialogue', 'SirLucan', 'SirMordredNPC', 'SirPalomedes',
              'SirGawainDialogue', 'TheLadyOfTheLake', 'ThrantaxDialogue', 'RenegadeKnightDialogue']:
    ADAPTERS[f'content/region/kandarin/seers/quest/merlinsquest/{_name}.java'] = (
        f'package content.region.kandarin.seers.quest.merlinsquest;\n'
        f'// Defined by MerlinCrystal.newInstance (recorded by definePlugins); never run here.\n'
        f'public class {_name} implements core.plugin.Plugin<Object> {{\n'
        f'    public core.plugin.Plugin<Object> newInstance(Object arg) {{ throw new IllegalStateException("{_name} is not modelled"); }}\n'
        f'    public Object fireEvent(String identifier, Object... args) {{ throw new IllegalStateException("{_name} is not modelled"); }}\n'
        f'}}\n')
