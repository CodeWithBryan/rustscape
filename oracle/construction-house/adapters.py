"""Recording adapters for the construction house oracle.

The activities adapters (oracle/activities/adapters.py, themselves over the
dynamic-regions ones) are the base: DynamicRegion, Region, RegionChunk,
RegionManager, MapZone and RegionZone run unchanged over the real cache
regions. This file drops the activity content, and replaces the player,
entity and ContentAPI stand-ins with ones that also answer HouseManager,
Room and HouseZone: the house manager of each player, the music player,
the interface manager, varps, audio, timers, logout listeners, the house
items removal, StaySeated and the servant.

`/* ORIGINAL_* */` markers are replaced with pinned original text at
generation time (see generate.py `markers`).
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


BASE = _load('construction_house_base_adapters', HERE.parent / 'activities' / 'adapters.py').ADAPTERS

DROPPED = [
    'core/api/ContentAPI.kt',
    'core/game/node/entity/Entity.java',
    'core/game/node/entity/player/Player.java',
    'oracle/content/TestActivity.java',
    'oracle/content/TestCutscenePlugin.java',
    'oracle/content/TestCutscene.kt',
    'core/api/utils/PlayerCamera.kt',
    'core/game/system/timer/impl/AntiMacro.kt',
]

OWN = {
    'core/api/ContentAPI.kt': '''package core.api
import core.game.node.entity.Entity
import core.game.node.entity.player.Player
import core.game.system.task.Pulse
import core.game.world.map.Location
import content.data.Quests
import core.tools.Log
// Identity hashes in a logged toString are written as "@hash" (they differ between runs and JVMs).
fun log(origin: Class<*>, type: Log, message: String) = oracle.Support.emit("log", type.name, message.replace(Regex("@[0-9a-f]+"), "@hash"))
fun closeInterface(player: Player): Boolean { player.interfaceManager.close(); return true }
fun getDynLevel(player: Player, skill: Int): Int = player.skills.getLevel(skill)
@JvmOverloads fun inInventory(player: Player, item: Int, amount: Int = 1): Boolean = player.inventory.contains(item, amount)
fun sendDialogueLines(player: Player, vararg message: String) = oracle.Support.emit("dialogueLines", player.name, message.toList())
@JvmOverloads fun addItemOrDrop(player: Player, id: Int, amount: Int = 1) { oracle.Support.emit("addItemOrDrop", player.name, id, amount); player.inventory.add(core.game.node.item.Item(id, amount)) }
@JvmOverloads fun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) = oracle.Support.emit("setVarp", player.name, varpIndex, value, save)
@JvmOverloads fun playAudio(player: Player, id: Int, delay: Int = 0, loops: Int = 1, location: Location? = null, radius: Int = 8) =
    oracle.Support.emit("playAudio", player.name, id, delay, loops, oracle.Support.coords(location))
fun sendMessage(player: Player, message: String) = oracle.Support.emit("message", player.name, message)
fun isQuestComplete(player: Player, quest: Quests): Boolean = throw UnsupportedOperationException()
fun hasLevelStat(player: Player, skill: Int, level: Int): Boolean = throw UnsupportedOperationException()
fun anyInInventory(player: Player, vararg ids: Int): Boolean = throw UnsupportedOperationException()
fun setVarbit(player: Player, varbit: Int, value: Int): Unit = throw UnsupportedOperationException()
fun getVarp(player: Player, varp: Int): Int = throw UnsupportedOperationException()
fun queueScript(entity: Entity, delay: Int = 1, strength: core.game.interaction.QueueStrength = core.game.interaction.QueueStrength.WEAK, persist: Boolean = false, script: (stage: Int) -> Boolean) {
    oracle.Support.emit("queueScript", entity.name, delay, strength.name, persist)
}
fun restartScript(entity: Entity): Boolean = throw UnsupportedOperationException()
fun stopExecuting(entity: Entity): Boolean = throw UnsupportedOperationException()
fun removeTimer(entity: Entity, identifier: String) = oracle.Support.emit("removeTimer", entity.name, identifier)
fun submitWorldPulse(pulse: Pulse) = core.game.world.GameWorld.Pulser.submit(pulse)
@JvmOverloads fun <T> removeAll(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    oracle.Support.emit("removeAll", player.name, item, container.name)
    return false
}
/* ORIGINAL_GET_ATTRIBUTE */
/* ORIGINAL_SET_ATTRIBUTE */
/* ORIGINAL_REMOVE_ATTRIBUTE */
/* ORIGINAL_REGISTER_LOGOUT_LISTENER */
/* ORIGINAL_CLEAR_LOGOUT_LISTENER */
''',
    'core/game/node/entity/Entity.java': '''package core.game.node.entity;
import core.game.node.Node;import core.game.world.map.Location;import core.game.world.map.zone.ZoneMonitor;
import core.game.event.Event;import core.game.event.EventHook;import core.game.system.task.Pulse;
import core.game.world.update.flag.context.Animation;
import java.util.*;
public class Entity extends Node{
 private final ZoneMonitor monitor=new ZoneMonitor(this);private final Walking walking=new Walking(this);
 private final Properties propertiesObject=new Properties(this);private final Locks locksObject=new Locks(this);
 private final PulseManager pulses=new PulseManager(this);
 public final Map<String,Object> attributeMap=new HashMap<>();
 public Entity(String name,Location l){super(name,l);}
 public ZoneMonitor getZoneMonitor(){return monitor;}
 public Walking getWalkingQueue(){return walking;}
 public Properties getProperties(){return propertiesObject;}
 public Locks getLocks(){return locksObject;}
 public PulseManager getPulseManager(){return pulses;}
 public String getUsername(){return name;}
 public core.game.node.entity.player.Player asPlayer(){return(core.game.node.entity.player.Player)this;}
 public void setLocation(Location l){oracle.Support.emit("setLocation",name,oracle.Support.coords(l));location=l;}
 public void setAttribute(String key,Object value){oracle.Support.emit("setAttribute",name,key,oracle.Support.value(value));attributeMap.put(key,value);}
 public <T> T getAttribute(String key){return(T)attributeMap.get(key);}
 public <T> T getAttribute(String key,T fail){Object o=attributeMap.get(key);if(o==null)return fail;return(T)o;}
 public void removeAttribute(String key){oracle.Support.emit("removeAttribute",name,key);attributeMap.remove(key);}
 public void lock(int ticks){oracle.Support.emit("lock",name,ticks);}
 public void unlock(){oracle.Support.emit("unlock",name);}
 public boolean animate(Animation a){oracle.Support.emit("animate",name,a.getId());return true;}
 public boolean isIgnoreMultiBoundaries(Entity t){throw new UnsupportedOperationException();}
 public int getId(){throw new UnsupportedOperationException();}
 public <T extends Event> void hook(Class<T> event,EventHook<T> hook){throw new UnsupportedOperationException();}
 public <T extends Event> void unhook(EventHook<T> hook){throw new UnsupportedOperationException();}
 public static class Walking{
  private final Entity owner;Walking(Entity e){owner=e;}
  public Location getFootPrint(){return owner.getLocation();}
  public void update(){oracle.Support.emit("walkingUpdate",owner.getName());}
  public void reset(){oracle.Support.emit("walkingReset",owner.getName());}
 }
 public static class Properties{
  private final Entity owner;Properties(Entity e){owner=e;}
  public Location teleportTarget;
  public void setTeleportLocation(Location l){oracle.Support.emit("teleportLocation",owner.getName(),oracle.Support.coords(l));teleportTarget=l;}
  public Location getTeleportLocation(){return teleportTarget;}
  public boolean isMultiZone(){throw new UnsupportedOperationException();}
 }
 public static class Locks{
  private final Entity owner;Locks(Entity e){owner=e;}
 }
 public static class PulseManager{
  private final Entity owner;PulseManager(Entity e){owner=e;}
  public void clear(){oracle.Support.emit("pulsesClear",owner.getName());}
  public void run(Pulse p){oracle.Support.emit("runPulse",owner.getName(),p.getClass().getName(),p.getDelay());oracle.Support.queue.add(p);}
 }
}''',
    'core/game/node/entity/player/Player.java': '''package core.game.node.entity.player;
import core.game.node.entity.Entity;import core.game.world.map.*;import core.game.world.map.build.DynamicRegion;
import core.game.dialogue.FacialExpression;import kotlin.jvm.functions.Function1;
import content.global.skill.construction.HouseManager;
import core.net.packet.PacketRepository;import core.net.packet.context.*;import core.net.packet.out.*;
import java.util.*;
public class Player extends Entity{
 public Location lastScene;private final Flags flagsObject=new Flags(this);private final Details detailsObject=new Details();
 private final Interfaces interfacesObject=new Interfaces(this);private final Dispatch dispatchObject=new Dispatch(this);
 private final Interpreter interpreterObject=new Interpreter(this);private final Music musicObject=new Music(this);
 private final core.game.node.entity.skill.Skills skillsObject=new core.game.node.entity.skill.Skills();
 public final Listeners listenerMap=new Listeners(this);
 public HouseManager house;
 public Player(String name,Location l){super(name,l);}
 public HouseManager getHouseManager(){return house;}
 public core.net.IoSession getSession(){return oracle.Support.session;}
 public Details getDetails(){return detailsObject;}
 public Flags getPlayerFlags(){return flagsObject;}
 public Interfaces getInterfaceManager(){return interfacesObject;}
 public Dispatch getPacketDispatch(){return dispatchObject;}
 public Interpreter getDialogueInterpreter(){return interpreterObject;}
 public Music getMusicPlayer(){return musicObject;}
 public core.game.node.entity.skill.Skills getSkills(){return skillsObject;}
 public HashMap<String,Function1<Player,kotlin.Unit>> getLogoutListeners(){return listenerMap;}
 public final oracle.Inventory inventoryModel=new oracle.Inventory(this);
 public boolean adminFlag,staffFlag;
 public oracle.Inventory getInventory(){return inventoryModel;}
 public boolean isAdmin(){return adminFlag;}
 public boolean isStaff(){return staffFlag;}
 public Holder getEquipment(){throw new UnsupportedOperationException();}
 public Holder getBank(){throw new UnsupportedOperationException();}
 public static class Holder{public boolean containsItem(core.game.node.item.Item i){throw new UnsupportedOperationException();}public int getAmount(core.game.node.item.Item i){throw new UnsupportedOperationException();}public boolean remove(core.game.node.item.Item i){throw new UnsupportedOperationException();}}
 public Skull getSkullManager(){throw new UnsupportedOperationException();}
 public static class Skull{public boolean isSkulled(){throw new UnsupportedOperationException();}}
 public void debug(String s){oracle.Support.emit("debug",name,s);}
 public void sendMessage(String s){oracle.Support.emit("message",name,s);}
 public boolean isArtificial(){return false;}
 public boolean isPlaying(){throw new UnsupportedOperationException("private ground items are outside this corpus");}
 public static class Details{public core.net.IoSession getSession(){return oracle.Support.session;}}
 public static class Flags{private final Player owner;Flags(Player p){owner=p;}public void setLastSceneGraph(Location l){owner.lastScene=l;}public Location getLastSceneGraph(){return owner.lastScene;}}
 public static class Interfaces{
  private final Player owner;Interfaces(Player p){owner=p;}
  public boolean close(){oracle.Support.emit("closeInterface",owner.getName());return true;}
  public void openComponent(int id){oracle.Support.emit("openComponent",owner.getName(),id);}
  public core.game.component.Component open(core.game.component.Component c){oracle.Support.emit("openComponent",owner.getName(),c.getId());return c;}
 }
 public static class Dispatch{
  private final Player owner;Dispatch(Player p){owner=p;}
  public void sendMessage(String m){oracle.Support.emit("message",owner.getName(),m);}
  public void sendString(String text,int iface,int child){oracle.Support.emit("string",owner.getName(),iface,child,text);}
 }
 public static class Interpreter extends core.game.dialogue.DialogueInterpreter{
  private final Player owner;Interpreter(Player p){super(p);owner=p;}
  public void sendDialogues(int npc,FacialExpression e,String... lines){oracle.Support.emit("npcDialogue",owner.getName(),npc,e==null?null:e.name(),Arrays.asList(lines));}
 }
 public static class Music{
  private final Player owner;Music(Player p){owner=p;}
  public void unlock(int id,boolean play){oracle.Support.emit("musicUnlock",owner.getName(),id,play);}
 }
 public static class Listeners extends HashMap<String,Function1<Player,kotlin.Unit>>{
  private final Player owner;Listeners(Player p){owner=p;}
  @Override public Function1<Player,kotlin.Unit> put(String k,Function1<Player,kotlin.Unit> v){oracle.Support.emit("logoutListener",owner.getName(),k);return super.put(k,v);}
  @Override public Function1<Player,kotlin.Unit> remove(Object k){oracle.Support.emit("removeLogoutListener",owner.getName(),k);return super.remove(k);}
 }
 /* ORIGINAL_UPDATE_SCENE_GRAPH */
}''',
    'core/game/node/entity/skill/Skills.java': '''package core.game.node.entity.skill;
public class Skills{
 public static final int PRAYER=5,FARMING=19,CONSTRUCTION=22;
 public int level=1;
 public int getLevel(int skill){return level;}
 public double addExperience(int skill,double xp,boolean playerMod){oracle.Support.emit("experience",skill,String.valueOf(xp),playerMod);return xp;}
 public int getStaticLevel(int skill){oracle.Support.emit("staticLevel",skill);return oracle.Support.answer("staticLevel",1);}
}''',
    'core/game/world/update/flag/context/Animation.java': '''package core.game.world.update.flag.context;
public class Animation{
 public static final Animation RESET=new Animation(-1);
 private final int animationId;
 public Animation(int id){animationId=id;}
 public static Animation create(int id){return new Animation(id);}
 public int getId(){return animationId;}
}''',
    'core/game/world/map/zone/ZoneBuilder.java': '''package core.game.world.map.zone;
public final class ZoneBuilder{
 /* ORIGINAL_ZONE_BUILDER_CONFIGURE */
}''',
    'content/global/skill/construction/decoration/StaySeated.kt': '''package content.global.skill.construction.decoration
import core.game.node.entity.player.Player
class StaySeated {
    companion object {
        const val STAY_SEATED_IDENTIFIER      = "con:stay-seated"
        const val ATTRIBUTE_SEATED            = "con:stay-seated:seated"
        const val ATTRIBUTE_STANDING_UP       = "con:stay-seated:standing"
        @JvmStatic fun unseat(player: Player, forced: Boolean) = oracle.Support.emit("unseat", player.name, forced)
    }
}
''',
    'content/global/skill/construction/Servant.java': '''package content.global.skill.construction;
public class Servant extends core.game.node.entity.npc.NPC{
 public Servant(){super("servant",0,null,null);}
 public static Servant parse(org.json.simple.JSONObject o){throw new UnsupportedOperationException("servants are outside this corpus");}
 public boolean isGreet(){throw new UnsupportedOperationException();}
 public ServantType getType(){throw new UnsupportedOperationException();}
 public void setWalkRadius(int r){throw new UnsupportedOperationException();}
}''',
    'content/global/skill/construction/BuildingUtils.java': '''package content.global.skill.construction;
import core.game.world.update.flag.context.Animation;import core.game.node.scenery.Scenery;
public final class BuildingUtils{
 public static final Animation BUILD_LOW_ANIM=Animation.create(3683);
 public static final Animation BUILD_MID_ANIM=Animation.create(3676);
 public static final Animation BUILD_HIGH_ANIM=Animation.create(3684);
 public static final Animation PLANT_ANIM=Animation.create(3691);
 public static final int WATERING_CAN=5340;
 /* ORIGINAL_IS_DOOR_HOTSPOT */
}''',
    'core/tools/StringUtils.java': 'package core.tools;public class StringUtils{/* ORIGINAL_IS_PLUS_N */\n/* ORIGINAL_FORMAT_DISPLAY_NAME */}',
    'core/game/node/item/Item.java': 'package core.game.node.item;public class Item extends core.game.node.Node{public final int itemId;private final int itemAmount;public Item(int id){this(id,1);}public Item(int id,int amount){super(null,null);itemId=id;itemAmount=amount;}public int getId(){return itemId;}public int getAmount(){return itemAmount;}}',
    'content/data/Quests.java': 'package content.data;public enum Quests{SHIELD_OF_ARRAV,THE_LOST_TRIBE,DRAGON_SLAYER,LOST_CITY}',
}

# Furnishing: the unchanged BuildingUtils, BuildOptionPlugin, NailType and ConstructionInterface over these.
DROPPED.append('content/global/skill/construction/BuildingUtils.java')
DROPPED.append('core/game/interaction/OptionHandler.java')
DROPPED.append('core/game/node/item/Item.java')
DROPPED.append('core/tools/RandomFunction.java')
OWN.pop('content/global/skill/construction/BuildingUtils.java')
OWN.pop('core/game/node/item/Item.java')
OWN.update({
    'oracle/Inventory.java': '''package oracle;
import core.game.node.item.Item;
/** The inventory: 28 slots, each item stackable (a recording model of Container's members furnishing calls). */
public class Inventory{
 private final core.game.node.entity.player.Player owner;public final Item[] slots=new Item[28];
 public Inventory(core.game.node.entity.player.Player p){owner=p;}
 public boolean contains(int id,int amount){int c=0;for(Item i:slots)if(i!=null&&i.getId()==id&&(c+=i.getAmount())>=amount)return true;return false;}
 public boolean containsItem(Item i){return contains(i.getId(),i.getAmount());}
 public boolean containsItems(Item... items){for(Item i:items)if(!containsItem(i))return false;return true;}
 public int getAmount(Item i){int c=0;for(Item s:slots)if(s!=null&&s.getId()==i.getId())c+=s.getAmount();return c;}
 public boolean remove(Item i){
  Support.emit("remove",owner.getName(),i.getId(),i.getAmount());
  if(!contains(i.getId(),i.getAmount()))return false;
  int left=i.getAmount();
  for(int s=0;s<28&&left>0;s++){Item x=slots[s];if(x==null||x.getId()!=i.getId())continue;int take=Math.min(left,x.getAmount());left-=take;slots[s]=x.getAmount()==take?null:new Item(x.getId(),x.getAmount()-take,s);}
  return true;
 }
 public boolean remove(Item... items){boolean all=true;for(Item i:items)if(!remove(i))all=false;return all;}
 public boolean add(Item i){for(int s=0;s<28;s++)if(slots[s]!=null&&slots[s].getId()==i.getId()){slots[s]=new Item(i.getId(),slots[s].getAmount()+i.getAmount(),s);return true;}for(int s=0;s<28;s++)if(slots[s]==null){slots[s]=new Item(i.getId(),i.getAmount(),s);return true;}return false;}
 public Item getItem(Item i){for(int s=0;s<28;s++)if(slots[s]!=null&&slots[s].getId()==i.getId())return slots[s];return null;}
 public Item replace(Item i,int slot){Support.emit("replace",owner.getName(),i.getId(),slot);Item old=slots[slot];slots[slot]=new Item(i.getId(),i.getAmount(),slot);return old;}
}''',
    'core/game/node/item/Item.java': '''package core.game.node.item;
public class Item extends core.game.node.Node{
 public final int itemId;private final int itemAmount;private final int slot;
 public Item(int id){this(id,1);}public Item(int id,int amount){this(id,amount,-1);}
 public Item(int id,int amount,int slot){super(null,null);itemId=id;itemAmount=amount;this.slot=slot;}
 public int getId(){return itemId;}public int getAmount(){return itemAmount;}public int getSlot(){return slot;}
 // Item.getName(): its definition's name, "item <id>" here (as ItemDefinition's).
 public String getName(){return "item "+itemId;}
}''',
    'core/tools/RandomFunction.java': '''package core.tools;
public class RandomFunction{
 public static int random(int max){throw new UnsupportedOperationException("random draws are outside this corpus");}
 public static int random(int a,int b){throw new UnsupportedOperationException("random draws are outside this corpus");}
 public static int normalRandDist(int max,int intensity){throw new UnsupportedOperationException("random draws are outside this corpus");}
 public static int getRandom(int max){return oracle.Support.random(max);}
}''',
    'core/cache/def/impl/ItemDefinition.java': '''package core.cache.def.impl;
/** Item names: "item <id>" (the names are the cache's live; the corpus checks which ids are asked). */
public class ItemDefinition{private final int itemId;private ItemDefinition(int id){itemId=id;}
 public static ItemDefinition forId(int id){return new ItemDefinition(id);}
 public String getName(){oracle.Support.emit("itemName",itemId);return "item "+itemId;}}''',
    'core/plugin/Plugin.java': 'package core.plugin;public interface Plugin<T>{Plugin<T> newInstance(T arg) throws Throwable;default Object fireEvent(String identifier,Object... args){return null;}}',
    'core/plugin/Initializable.java': 'package core.plugin;public @interface Initializable{}',
    'core/plugin/ClassScanner.java': 'package core.plugin;public class ClassScanner{public static void definePlugin(Plugin<?> p){oracle.Support.definePlugin(p);}}',
    'core/game/interaction/OptionHandler.java': '''package core.game.interaction;
public abstract class OptionHandler implements core.plugin.Plugin<Object>{
 public abstract boolean handle(core.game.node.entity.player.Player player,core.game.node.Node node,String option);
}''',
    'core/game/dialogue/DialogueInterpreter.java': '''package core.game.dialogue;
import core.game.node.entity.player.Player;
public class DialogueInterpreter{
 private final Player owner;public DialogueInterpreter(Player p){owner=p;}
 public static int getDialogueKey(String name){return 1<<16|name.hashCode();}
 public boolean open(String key,Object... args){oracle.Support.openDialogue(owner,key,args);return true;}
 public core.game.component.Component sendOptions(Object title,String... options){oracle.Support.emit("options",owner.getName(),String.valueOf(title),java.util.Arrays.asList(options));return null;}
 public core.game.component.Component sendPlainMessage(boolean hideContinue,String... messages){oracle.Support.emit("plainMessage",owner.getName(),hideContinue,java.util.Arrays.asList(messages));return null;}
}''',
    'core/game/dialogue/DialoguePlugin.java': '''package core.game.dialogue;
import core.game.node.entity.player.Player;
public abstract class DialoguePlugin implements core.plugin.Plugin<Player>{
 protected Player player;protected DialogueInterpreter interpreter;protected int stage;
 public DialoguePlugin(){}
 public DialoguePlugin(Player player){this.player=player;if(player!=null)interpreter=player.getDialogueInterpreter();}
 public abstract DialoguePlugin newInstance(Player player);
 public abstract boolean open(Object... args);
 public abstract boolean handle(int interfaceId,int buttonId);
 public abstract int[] getIds();
 public core.game.component.Component options(final String... options){return interpreter.sendOptions("Select an Option",options);}
 // DialogueInterpreter.close() of the open dialogue: the plugin's close().
 public boolean close(){return true;}
 public void end(){oracle.Support.emit("dialogueEnd",player.getName());if(oracle.Support.closeDialogue(this))close();}
}''',
    'core/game/interaction/InterfaceListener.kt': '''package core.game.interaction
import core.api.ContentInterface
import core.game.component.Component
import core.game.node.entity.player.Player
interface InterfaceListener : ContentInterface {
    fun defineInterfaceListeners()
    fun on(componentID: Int, handler: (player: Player, component: Component, opcode: Int, buttonID: Int, slot: Int, itemID: Int) -> Boolean) {
        oracle.Support.onInterface(componentID, handler)
    }
}
''',
    'core/api/ContentInterface.java': 'package core.api;public interface ContentInterface{}',
    'content/global/skill/construction/decoration/workshop/WorkbenchListeners.kt': '''package content.global.skill.construction.decoration.workshop
import core.game.node.entity.player.Player
import content.global.skill.construction.Decoration
class WorkbenchListeners {
    companion object {
        const val ATTRIBUTE_FLATPACK_MODE         = "con:workbench:active"
        const val ATTRIBUTE_WORKBENCH_ID          = "con:workbench:id"
        const val ATTRIBUTE_WORKBENCH_SELECTION   = "con:workbench:hotspot"
        @JvmStatic fun getBenchLevel(workbenchId: Int): Int = throw UnsupportedOperationException("the workshop is outside this corpus")
        @JvmStatic fun produceFlatpack(player: Player, deco: Decoration): Unit = throw UnsupportedOperationException("the workshop is outside this corpus")
    }
}
''',
})

OWN['core/game/world/map/Location.kt'] = BASE['core/game/world/map/Location.kt'].replace('    /* ORIGINAL_LOCATION_MEMBERS */', '''    /* ORIGINAL_LOCATION_MEMBERS */
    // Node.getLocation() of a Location (its own location).
    fun getLocation(): Location = this''')
OWN.update({
    'core/net/packet/context/ContainerContext.java': '''package core.net.packet.context;
import core.game.node.entity.player.Player;import core.game.node.item.Item;
public class ContainerContext implements core.net.packet.Context{
 public final Player player;public final int interfaceId,childId,containerType;public final Item[] items;
 public ContainerContext(Player player,int interfaceId,int childId,int containerType,Item[] items,boolean split){this.player=player;this.interfaceId=interfaceId;this.childId=childId;this.containerType=containerType;this.items=items;}
 public Player getPlayer(){return player;}
}''',
    'core/net/packet/out/ContainerPacket.java': '''package core.net.packet.out;
import core.net.packet.context.ContainerContext;
public class ContainerPacket implements core.net.packet.OutgoingPacket<ContainerContext>{
 public void send(ContainerContext c){
  java.util.List<Object> ids=new java.util.ArrayList<>();
  for(core.game.node.item.Item i:c.items)ids.add(i==null?null:i.getId());
  oracle.Support.emit("container",c.player.getName(),c.interfaceId,c.childId,c.containerType,ids);
 }
}''',
})

ADAPTERS = {k: v for k, v in BASE.items() if k not in DROPPED}
ADAPTERS.update(OWN)
