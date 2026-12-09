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
 public int getAmount(int id){return getAmount(new Item(id));}
 public int freeSlots(){int c=0;for(Item s:slots)if(s==null)c++;return c;}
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

# ------------------------------------------------------------------ servants
# The unchanged Servant, HouseServantDialogue and HouseServantPlugin over these: the servant is an NPC of the
# NPC adapter (`new NPC(id)`, recorded "npcNew"), whose init() records "npcInit" without RegionManager.move (its
# chunk membership is not modelled); its pulse manager records what is run on it and answers isMovingPulse from
# the last MovementPulse run and not cleared; the bank is oracle.Bank; the inventory gains freeSlots and
# getAmount(id); Item's amount is mutable (Servant.getItem().setAmount); the appearance's gender and the ironman
# mode come from the case's player ("male", "ironman").
OWN.pop('content/global/skill/construction/Servant.java')
OWN['core/game/node/entity/player/Player.java'] = OWN['core/game/node/entity/player/Player.java'].replace(
    ' public Holder getBank(){throw new UnsupportedOperationException();}\n',
    ''' public final oracle.Bank bankModel=new oracle.Bank(this);
 public oracle.Bank getBank(){return bankModel;}
 public boolean maleFlag=true;public String ironmanMode="NONE";
 public Appearance getAppearance(){return new Appearance(this);}
 public static class Appearance{private final Player owner;Appearance(Player p){owner=p;}public boolean isMale(){return owner.maleFlag;}}
 public core.game.node.entity.player.link.IronmanManager getIronmanManager(){return new core.game.node.entity.player.link.IronmanManager(this,core.game.node.entity.player.link.IronmanMode.valueOf(ironmanMode));}
''').replace(
    ''' public static class Interpreter extends core.game.dialogue.DialogueInterpreter{
  private final Player owner;Interpreter(Player p){super(p);owner=p;}''',
    ''' public static class Interpreter extends core.game.dialogue.DialogueInterpreter{
  private final Player owner;Interpreter(Player p){super(p);owner=p;}
  public core.game.component.Component sendDialogues(int npc,FacialExpression e,boolean hide,String... lines){throw new UnsupportedOperationException();}''')
OWN['core/game/node/entity/Entity.java'] = OWN['core/game/node/entity/Entity.java'].replace(
    ' public <T> T getAttribute(String key){',
    ' public Map<String,Object> getAttributes(){return attributeMap;}\n public <T> T getAttribute(String key){').replace(
    ''' public static class Locks{
  private final Entity owner;Locks(Entity e){owner=e;}
 }''', ''' public static class Locks{
  private final Entity owner;Locks(Entity e){owner=e;}
  public void lockMovement(int ticks){oracle.Support.emit("lockMovement",owner.getName(),ticks);}
  public void unlockMovement(){oracle.Support.emit("unlockMovement",owner.getName());}
 }''').replace(
    ''' public static class PulseManager{
  private final Entity owner;PulseManager(Entity e){owner=e;}
  public void clear(){oracle.Support.emit("pulsesClear",owner.getName());}''',
    ''' public static class PulseManager{
  private final Entity owner;PulseManager(Entity e){owner=e;}
  private boolean moving;
  public void clear(){oracle.Support.emit("pulsesClear",owner.getName());moving=false;}
  public void clear(core.game.node.entity.impl.PulseType t){oracle.Support.emit("pulsesClear",owner.getName(),t.name());moving=false;}
  public boolean isMovingPulse(){return moving;}
  /** A pulse run on an NPC (the servant's MovementPulse): recorded, not ticked (movement is not modelled). */
  public void run(Pulse p,core.game.node.entity.impl.PulseType t){oracle.Support.emit("runPulse",owner.getName(),p.getClass().getName(),t.name());moving=p instanceof core.game.interaction.MovementPulse;}''')
OWN['core/game/node/entity/npc/NPC.java'] = '''package core.game.node.entity.npc;
import core.game.node.entity.Entity;import core.game.world.map.*;
public class NPC extends Entity{
 private final int npcId;private boolean aggressiveFlag,respawnFlag,walksFlag;
 public NPC(String name,int id,Location l,Direction d){super(name,l);npcId=id;direction=d;}
 public NPC(int id){super(oracle.Support.npcName(),null);npcId=id;oracle.Support.emit("npcNew",name,id);}
 public static NPC create(int id,Location l,Direction d){NPC n=new NPC(oracle.Support.copyName(),id,l,d);oracle.Support.emit("npcCreate",n.getName(),id,oracle.Support.coords(l),d==null?null:d.name());return n;}
 public int getId(){return npcId;}
 public boolean isAggressive(){return aggressiveFlag;}
 public boolean isRespawn(){return respawnFlag;}
 public boolean isWalks(){return walksFlag;}
 public void setAggressive(boolean v){oracle.Support.emit("npcAggressive",name,v);aggressiveFlag=v;}
 public void setRespawn(boolean v){oracle.Support.emit("npcRespawn",name,v);respawnFlag=v;}
 public void setWalks(boolean v){oracle.Support.emit("npcWalks",name,v);walksFlag=v;}
 public void setWalkRadius(int r){oracle.Support.emit("npcWalkRadius",name,r);}
 public void init(){oracle.Support.emit("npcInit",name);}
 public void clear(){oracle.Support.emit("npcClear",name);}
 public boolean invisibleFlag;
 public void setInvisible(boolean v){oracle.Support.emit("setInvisible",name,v);invisibleFlag=v;}
 public void onRegionInactivity(){oracle.Support.emit("regionInactivity",name);}
 public void setDialoguePlayer(core.game.node.entity.player.Player p){}
 public NPC asNpc(){return this;}
}'''
OWN['core/game/node/item/Item.java'] = OWN['core/game/node/item/Item.java'].replace(
    'public final int itemId;private final int itemAmount;', 'public final int itemId;private int itemAmount;').replace(
    'public int getAmount(){return itemAmount;}', 'public int getAmount(){return itemAmount;}public void setAmount(int a){itemAmount=a;}')
OWN['core/game/dialogue/DialogueInterpreter.java'] = OWN['core/game/dialogue/DialogueInterpreter.java'].replace(
    ' public core.game.component.Component sendOptions(',
    ''' /** open(dialogueKey, args): the NPC argument's setDialoguePlayer, walking queue reset and pulse clear, then the plugin. */
 public boolean open(int key,Object... args){
  if(args.length>0&&args[0] instanceof core.game.node.entity.npc.NPC){core.game.node.entity.npc.NPC n=(core.game.node.entity.npc.NPC)args[0];n.setDialoguePlayer(owner);n.getWalkingQueue().reset();n.getPulseManager().clear();}
  return oracle.Support.openDialogueId(owner,key,args);
 }
 public core.game.component.Component sendDialogues(core.game.node.entity.Entity e,FacialExpression x,String... lines){oracle.Support.emit("dialogues",owner.getName(),e.getName(),e instanceof core.game.node.entity.npc.NPC?((core.game.node.entity.npc.NPC)e).getId():-1,x==null?null:x.name(),java.util.Arrays.asList(lines));return null;}
 public core.game.component.Component sendDialogue(String... lines){oracle.Support.emit("dialogue",owner.getName(),java.util.Arrays.asList(lines));return null;}
 public core.game.component.Component sendOptions(''')
OWN['core/game/dialogue/DialoguePlugin.java'] = OWN['core/game/dialogue/DialoguePlugin.java'].replace(
    ' protected Player player;protected DialogueInterpreter interpreter;protected int stage;',
    ' protected Player player;protected DialogueInterpreter interpreter;protected int stage;protected core.game.node.entity.npc.NPC npc;').replace(
    ' // DialogueInterpreter.close()',
    ''' public core.game.component.Component player(final String... messages){return interpreter.sendDialogues(player,null,messages);}
 // DialogueInterpreter.close()''')
OWN.update({
    'oracle/Bank.java': '''package oracle;
import core.game.node.item.Item;
/** The bank: ids to amounts (every item stacks), from the case's player "bank". */
public class Bank{
 private final core.game.node.entity.player.Player owner;public final java.util.TreeMap<Integer,Integer> items=new java.util.TreeMap<>();
 public Bank(core.game.node.entity.player.Player p){owner=p;}
 public boolean containsItem(Item i){return items.getOrDefault(i.getId(),0)>=i.getAmount();}
 public int getAmount(int id){return items.getOrDefault(id,0);}
 public int getAmount(Item i){return getAmount(i.getId());}
 public boolean remove(Item i){Support.emit("bankRemove",owner.getName(),i.getId(),i.getAmount());if(!containsItem(i))return false;int left=items.get(i.getId())-i.getAmount();if(left==0)items.remove(i.getId());else items.put(i.getId(),left);return true;}
}''',
    'core/game/node/entity/player/link/IronmanManager.java': '''package core.game.node.entity.player.link;
import core.game.node.entity.player.Player;
public class IronmanManager{
 private final Player player;private IronmanMode mode;
 public IronmanManager(Player p,IronmanMode m){player=p;mode=m;}
 /* ORIGINAL_CHECK_RESTRICTION_STANDARD */
 /* ORIGINAL_CHECK_RESTRICTION */
 /* ORIGINAL_IS_IRONMAN */
}''',
    'core/game/interaction/NodeUsageEvent.java': '''package core.game.interaction;
import core.game.node.Node;import core.game.node.item.Item;import core.game.node.entity.player.Player;
public final class NodeUsageEvent{
 private final Player player;private final Item used;private final Node with;
 public NodeUsageEvent(Player p,int iface,Item used,Node with){player=p;this.used=used;this.with=with;}
 public Player getPlayer(){return player;}public Item getUsedItem(){return used;}public Node getUsedWith(){return with;}
}''',
    'core/game/interaction/UseWithHandler.java': '''package core.game.interaction;
public abstract class UseWithHandler implements core.plugin.Plugin<Object>{
 public static final int NPC_TYPE=1;
 private final int[] allowed;
 public UseWithHandler(int... allowed){this.allowed=allowed;}
 public static void addHandler(int id,int type,UseWithHandler handler){oracle.Support.emit("addHandler",id,type);oracle.Support.useHandler=handler;}
 public abstract boolean handle(NodeUsageEvent event);
}''',
    'content/global/handlers/iface/SawmillPlankInterface.java': '''package content.global.handlers.iface;
import core.game.node.item.Item;
public final class SawmillPlankInterface{
 /* ORIGINAL_PLANK */
}''',
})
OWN['core/game/node/Node.java'] = BASE['core/game/node/Node.java'].replace(
    ' public boolean isRenderable(){return renderable;}',
    ' public boolean isRenderable(){return renderable;}\n public core.game.node.entity.npc.NPC asNpc(){return null;}\n'
    ' public core.game.node.scenery.Scenery asScenery(){return(core.game.node.scenery.Scenery)this;}')

# ------------------------------------------------------------------ the chapel
# The unchanged BoneOfferPlugin, BurnerListener, ShieldBlessingPlugin and Bones over these: submitIndividualPulse
# runs the pulse manager's run(pulse) (recorded "runPulse", ticked by the fixed-order pulser); Skills'
# two-argument addExperience is the original's (playerMod false); the animator records "animate" as
# Entity.animate; sendPositionedGraphics records "positionedGraphics"; RandomFunction.random(a, b) is scripted
# by the case's answers ("randomBetween", default a); UseWithHandler keeps every OBJECT_TYPE handler with its
# items (Support "useOn" dispatches to the first that allows the item, as UseWithHandler.run); InteractionListener
# keeps its handlers by "TYPE|id|option" (Support "interact").
OWN['core/api/ContentAPI.kt'] += 'fun submitIndividualPulse(entity: Entity, pulse: Pulse) { entity.pulseManager.run(pulse) }\n'
OWN['core/game/node/entity/skill/Skills.java'] = OWN['core/game/node/entity/skill/Skills.java'].replace(
    ' public int getStaticLevel(int skill){',
    ' public double addExperience(int skill,double xp){return addExperience(skill,xp,false);}\n public int getStaticLevel(int skill){')
OWN['core/game/node/entity/Entity.java'] = OWN['core/game/node/entity/Entity.java'].replace(
    ' public boolean animate(Animation a){oracle.Support.emit("animate",name,a.getId());return true;}',
    ''' public boolean animate(Animation a){oracle.Support.emit("animate",name,a.getId());return true;}
 public Animator getAnimator(){return new Animator(this);}
 public static class Animator{private final Entity owner;Animator(Entity e){owner=e;}public boolean animate(Animation a){return owner.animate(a);}}''')
OWN['core/game/node/entity/player/Player.java'] = OWN['core/game/node/entity/player/Player.java'].replace(
    '  public void sendString(String text,int iface,int child){',
    '''  public void sendPositionedGraphics(core.game.world.update.flag.context.Graphics g,Location l){oracle.Support.emit("positionedGraphics",owner.getName(),g.getId(),oracle.Support.coords(l));}
  public void sendString(String text,int iface,int child){''')
OWN['core/tools/RandomFunction.java'] = OWN['core/tools/RandomFunction.java'].replace(
    ' public static int random(int a,int b){throw new UnsupportedOperationException("random draws are outside this corpus");}',
    ' public static int random(int a,int b){int v=oracle.Support.answer("randomBetween",a);oracle.Support.emit("randomBetween",a,b,v);return v;}')
OWN['core/game/interaction/UseWithHandler.java'] = '''package core.game.interaction;
public abstract class UseWithHandler implements core.plugin.Plugin<Object>{
 public static final int NPC_TYPE=1,OBJECT_TYPE=2;
 private final int[] allowed;
 public UseWithHandler(int... allowed){this.allowed=allowed;}
 public int[] getAllowed(){return allowed;}
 public static void addHandler(int id,int type,UseWithHandler handler){oracle.Support.emit("addHandler",id,type);oracle.Support.useHandler=handler;if(type==OBJECT_TYPE&&!oracle.Support.objectHandlers.contains(handler))oracle.Support.objectHandlers.add(handler);}
 public abstract boolean handle(NodeUsageEvent event);
}'''
OWN['core/game/world/update/flag/context/Graphics.java'] = '''package core.game.world.update.flag.context;
public class Graphics{private final int graphicsId;public Graphics(int id){graphicsId=id;}public int getId(){return graphicsId;}}'''
OWN['core/game/interaction/InteractionListener.kt'] = '''package core.game.interaction
import core.game.node.Node
import core.game.node.entity.player.Player
/** Adapter: the handlers by "TYPE|id|option" for Support "interact"; each registration is recorded. */
interface InteractionListener {
    fun on(ids: IntArray, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) {
        for (id in ids) for (o in option) {
            oracle.Support.emit("listener", type.name, id, o)
            oracle.Support.listeners[type.name + "|" + id + "|" + o] = handler
        }
    }
    fun defineListeners()
}'''

# ------------------------------------------------------------------ the doors
# The unchanged ConstructionDoorPlugin over DoorActionHandler's original open, openFence, getRotationPoint,
# getAdjacentDoor and getSecondDoor (inserted at generation time); RegionManager, Scenery, SceneryBuilder and the
# restore pulse are the dynamic-regions set's.
OWN['core/game/global/action/DoorActionHandler.java'] = '''package core.game.global.action;
import core.game.node.entity.Entity;
import core.game.node.scenery.Scenery;
import core.game.node.scenery.SceneryBuilder;
import core.game.world.map.Direction;
import core.game.world.map.Location;
import core.game.world.map.RegionManager;
import java.awt.Point;
public final class DoorActionHandler{
 /* ORIGINAL_DOOR_OPEN */
 /* ORIGINAL_DOOR_OPEN_FENCE */
 /* ORIGINAL_DOOR_ROTATION_POINT */
 /* ORIGINAL_DOOR_ADJACENT */
 /* ORIGINAL_DOOR_SECOND */
}'''

# ------------------------------------------------------------------ the study
# The unchanged LecternPlugin (with TeleTabInterface), TelescopePlugin and MagicStaff over these: the player's
# spellbook ("spellbook", default 192), bones-to-peaches flag ("peaches"), worn items ("equipment") and the diary
# (recorded "diary"); Entity.lock() records "lock" with no ticks; sendMessages records each message;
# InterfaceListener.onOpen keeps its handler, which Interfaces.open runs as the InterfaceManager does; Skills.MAGIC;
# TeleTabsListener.TeleTabs holds only the tablets' item ids, PlagueCityListeners only the attribute name,
# DiaryType only VARROCK; ShootingStarPlugin.getStar() is a star whose ticks the case answers ("starTicks").
OWN['core/game/node/entity/Entity.java'] = OWN['core/game/node/entity/Entity.java'].replace(
    ' public void lock(int ticks){oracle.Support.emit("lock",name,ticks);}',
    ' public void lock(int ticks){oracle.Support.emit("lock",name,ticks);}\n public void lock(){oracle.Support.emit("lock",name);}')
OWN['core/game/node/entity/player/Player.java'] = OWN['core/game/node/entity/player/Player.java'].replace(
    ' public Holder getEquipment(){throw new UnsupportedOperationException();}',
    ''' public Worn getEquipment(){return wornObject;}
 public final Worn wornObject=new Worn();
 public static class Worn extends Holder{public final java.util.Set<Integer> ids=new java.util.TreeSet<>();
  public boolean containsAtLeastOneItem(int[] items){for(int i:items)if(ids.contains(i))return true;return false;}}
 public int spellBook=192;public boolean peaches;
 public Book getSpellBookManager(){return new Book(this);}
 public static class Book{private final Player owner;Book(Player p){owner=p;}public int getSpellBook(){return owner.spellBook;}}
 public Saved getSavedData(){return new Saved(this);}
 public static class Saved{public final Activity activityData;Saved(Player p){activityData=new Activity(p);}}
 public static class Activity{private final Player owner;Activity(Player p){owner=p;}public boolean isBonesToPeaches(){return owner.peaches;}}
 public Diaries getAchievementDiaryManager(){return new Diaries();}
 public static class Diaries{public void finishTask(Player p,core.game.node.entity.player.link.diary.DiaryType t,int level,int task){oracle.Support.emit("diary",p.getName(),t.name(),level,task);}}
 public void sendMessages(String... messages){for(String m:messages)oracle.Support.emit("message",name,m);}''').replace(
    '  public core.game.component.Component open(core.game.component.Component c){oracle.Support.emit("openComponent",owner.getName(),c.getId());return c;}',
    '  public core.game.component.Component open(core.game.component.Component c){oracle.Support.emit("openComponent",owner.getName(),c.getId());oracle.Support.opened(owner,c);return c;}')
OWN['core/game/node/entity/skill/Skills.java'] = OWN['core/game/node/entity/skill/Skills.java'].replace(
    ' public static final int PRAYER=5,FARMING=19,CONSTRUCTION=22;', ' public static final int PRAYER=5,MAGIC=6,FARMING=19,CONSTRUCTION=22;')
OWN['core/game/interaction/InterfaceListener.kt'] = OWN['core/game/interaction/InterfaceListener.kt'].replace(
    '''        oracle.Support.onInterface(componentID, handler)
    }''', '''        oracle.Support.onInterface(componentID, handler)
    }
    fun onOpen(componentID: Int, handler: (player: Player, component: Component) -> Boolean) {
        oracle.Support.onOpen(componentID, handler)
    }''')
OWN['content/global/handlers/item/TeleTabsListener.kt'] = '''package content.global.handlers.item
class TeleTabsListener {
    enum class TeleTabs(val item: Int) {
        ADDOUGNE_TELEPORT(8011), CAMELOT_TELEPORT(8010), FALADOR_TELEPORT(8009), LUMBRIDGE_TELEPORT(8008),
        VARROCK_TELEPORT(8007), WATCH_TOWER_TELEPORT(8012)
    }
}
'''
OWN['content/region/kandarin/ardougne/quest/plaguecity/PlagueCityListeners.kt'] = '''package content.region.kandarin.ardougne.quest.plaguecity
class PlagueCityListeners {
    companion object {
        const val ARDOUGNE_TELE_ATTRIBUTE = "/save:Ardougne:teleport"
    }
}
'''
OWN['core/game/node/entity/player/link/diary/DiaryType.java'] = 'package core.game.node.entity.player.link.diary;public enum DiaryType{VARROCK}'
OWN['content/global/activity/shootingstar/ShootingStarPlugin.kt'] = '''package content.global.activity.shootingstar
class ShootingStar(var ticks: Int)
class ShootingStarPlugin {
    companion object {
        @JvmStatic fun getStar(): ShootingStar = ShootingStar(oracle.Support.answer("starTicks", 0))
    }
}
'''

# ------------------------------------------------------------------ the portal chamber
# The unchanged PortalChamberPlugin (with DirectPortalDialogue) and PortalChamberDialogue over these: Rune holds only
# the six runes' item ids; Quests gains DESERT_TREASURE, whose completion the case answers ("desertTreasure",
# recorded "questComplete"); InterfaceManager.closeSingleTab records "closeSingleTab"; Entity.teleport(location) is
# the original's setTeleportLocation; Node.getId() throws (Scenery overrides it).
OWN['content/global/skill/runecrafting/Rune.java'] = """package content.global.skill.runecrafting;
public enum Rune{FIRE(554),AIR(556),LAW(563),EARTH(557),WATER(555),BLOOD(565);
 private final int runeId;Rune(int id){runeId=id;}
 public core.game.node.item.Item getRune(){return new core.game.node.item.Item(runeId);}}"""
OWN['content/data/Quests.java'] = 'package content.data;public enum Quests{SHIELD_OF_ARRAV,THE_LOST_TRIBE,DRAGON_SLAYER,LOST_CITY,DESERT_TREASURE}'
OWN['core/api/ContentAPI.kt'] = OWN['core/api/ContentAPI.kt'].replace(
    'fun isQuestComplete(player: Player, quest: Quests): Boolean = throw UnsupportedOperationException()',
    'fun isQuestComplete(player: Player, quest: Quests): Boolean { val done = oracle.Support.answer("desertTreasure", false); oracle.Support.emit("questComplete", player.name, quest.name, done); return done }')
OWN['core/game/node/entity/player/Player.java'] = OWN['core/game/node/entity/player/Player.java'].replace(
    '  public boolean close(){oracle.Support.emit("closeInterface",owner.getName());return true;}',
    '  public boolean close(){oracle.Support.emit("closeInterface",owner.getName());return true;}\n  public void closeSingleTab(){oracle.Support.emit("closeSingleTab",owner.getName());}')

OWN['core/game/node/Node.java'] = OWN['core/game/node/Node.java'].replace(
    ' public String getName(){return name;}',
    ' public String getName(){return name;}\n public int getId(){throw new UnsupportedOperationException();}')
OWN['core/game/node/entity/Entity.java'] = OWN['core/game/node/entity/Entity.java'].replace(
    ' public void lock(){', ' public void teleport(Location l){propertiesObject.setTeleportLocation(l);}\n public void lock(){')

# ------------------------------------------------------------------ the workshop
# The unchanged WorkbenchListeners, FlatpackListener and StaySeated (replacing their stand-ins) over these: ContentAPI
# removeAttributes/getScenery/openInterface/lock/getAnimation/rewardXP as the original, removeItemsIfPlayerHasEnough
# and replaceScenery inserted; animate records "animate"; resetAnimator records "resetAnimator"; amountInInventory and
# removeItem over the inventory model; the scripts (queueScript, delayScript, stopExecuting), forceMove (recorded
# "forceMove", its callback run with the player placed at the destination) and registerTimer/removeTimer (recorded
# "registerTimer"/"removeTimer"/"removeTimerOf", the timer's onRemoval run) are Support's tick model;
# Animation.getDuration is answered by the case ("duration<id>", 1); Animator.getAnimation ("animation") and
# animationFinished ("animationFinished") are answered; findLocalNPCs (recorded) answers one NPC fighting the player
# when the case answers "hostile". InteractionListener.onUseWith and InterfaceListener.onClose keep their handlers for
# Support "use" and "close".
OWN['core/api/ContentAPI.kt'] = OWN['core/api/ContentAPI.kt'].replace(
    'import core.tools.Log\n', 'import core.tools.Log\nimport core.game.node.scenery.Scenery\nimport core.game.node.scenery.SceneryBuilder\nimport core.game.node.item.Item\n', 1)
for _name in ['content/global/skill/construction/decoration/workshop/WorkbenchListeners.kt',
              'content/global/skill/construction/decoration/StaySeated.kt']:
    OWN.pop(_name)
_QUEUE = '''    oracle.Support.emit("queueScript", entity.name, delay, strength.name, persist)
}'''
assert _QUEUE in OWN['core/api/ContentAPI.kt']
OWN['core/api/ContentAPI.kt'] = OWN['core/api/ContentAPI.kt'].replace(
    'fun stopExecuting(entity: Entity): Boolean = throw UnsupportedOperationException()\n',
    'fun stopExecuting(entity: Entity): Boolean = true\n').replace(
    _QUEUE, _QUEUE[:-1] + '    oracle.Support.queueScript(entity, delay, script)\n}').replace(
    'fun removeTimer(entity: Entity, identifier: String) = oracle.Support.emit("removeTimer", entity.name, identifier)',
    'fun removeTimer(entity: Entity, identifier: String) = oracle.Support.removeTimer(entity, identifier)') + '''fun removeAttributes(entity: Entity, vararg attributes: String) { for (attribute in attributes) removeAttribute(entity, attribute) }
fun getScenery(loc: Location): core.game.node.scenery.Scenery? = core.game.world.map.RegionManager.getObject(loc)
fun openInterface(player: Player, id: Int) { player.interfaceManager.open(core.game.component.Component(id)) }
fun lock(entity: Entity, duration: Int) { entity.lock(duration) }
fun getAnimation(id: Int): core.game.world.update.flag.context.Animation = core.game.world.update.flag.context.Animation(id)
fun rewardXP(player: Player, skill: Int, amount: Double) { player.skills.addExperience(skill, amount) }
fun amountInInventory(player: Player, id: Int): Int = player.inventory.getAmount(id)
@JvmOverloads fun <T> removeItem(player: Player, item: T, container: Container = Container.INVENTORY): Boolean {
    val it = when (item) { is core.game.node.item.Item -> item; is Int -> core.game.node.item.Item(item); else -> throw IllegalStateException() }
    return player.inventory.remove(it)
}
/* ORIGINAL_REMOVE_ITEMS_IF_ENOUGH */
/* ORIGINAL_REPLACE_SCENERY */
fun <T> animate(entity: Entity, anim: T, forced: Boolean = false) { entity.animate(core.game.world.update.flag.context.Animation(anim as Int)) }
fun resetAnimator(player: Player) = oracle.Support.emit("resetAnimator", player.name)
fun delayScript(entity: Entity, ticks: Int): Boolean { oracle.Support.delayScript(ticks); return false }
fun animationFinished(entity: Entity): Boolean = oracle.Support.answer("animationFinished", true)
fun findLocalNPCs(location: Location, distance: Int): List<core.game.node.entity.npc.NPC> = oracle.Support.localNpcs(location, distance)
fun forceMove(player: Player, start: Location, dest: Location, startArrive: Int, destArrive: Int, dir: core.game.world.map.Direction? = null, anim: Int = 819, callback: (() -> Unit)? = null) {
    oracle.Support.emit("forceMove", player.name, oracle.Support.coords(start), oracle.Support.coords(dest), startArrive, destArrive, dir?.name, anim)
    oracle.Support.forceMove(player, dest, callback)
}
fun registerTimer(entity: Entity, timer: core.game.system.timer.RSTimer?) {
    if (timer == null) return
    oracle.Support.emit("registerTimer", entity.name, timer.identifier)
    oracle.Support.registerTimer(entity, timer)
}
inline fun <reified T : core.game.system.timer.RSTimer> removeTimer(entity: Entity) = oracle.Support.removeTimerOf(entity, T::class.java)
'''
OWN['core/game/system/timer/RSTimer.kt'] = '''package core.game.system.timer
import core.game.node.entity.Entity
abstract class RSTimer(var runInterval: Int, val identifier: String = "generictimer", val isSoft: Boolean = false, val isAuto: Boolean = false) {
    abstract fun run(entity: Entity): Boolean
    open fun onRemoval(entity: Entity) {}
    open fun getTimer(vararg args: Any): RSTimer = this
}
abstract class PersistTimer(runInterval: Int, identifier: String, isSoft: Boolean = false, isAuto: Boolean = false) : RSTimer(runInterval, identifier, isSoft, isAuto)
'''
OWN['core/tools/TickUtils.kt'] = 'package core.tools\nfun ticksToCycles(ticks: Int): Int = ticks * (600 / 20)\n'
OWN['core/game/world/update/flag/context/Animation.java'] = OWN['core/game/world/update/flag/context/Animation.java'].replace(
    ' public int getId(){return animationId;}',
    ' public int getId(){return animationId;}\n public int getDuration(){return oracle.Support.answer("duration"+animationId,1);}')
_ANIMATOR = 'public static class Animator{private final Entity owner;Animator(Entity e){owner=e;}public boolean animate(Animation a){return owner.animate(a);}}'
assert _ANIMATOR in OWN['core/game/node/entity/Entity.java']
OWN['core/game/node/entity/Entity.java'] = OWN['core/game/node/entity/Entity.java'].replace(
    _ANIMATOR, _ANIMATOR[:-1] + '\n  public Animation getAnimation(){Integer id=oracle.Support.answer("animation",null);return id==null?null:new Animation(id);}}').replace(
    '  public boolean isMultiZone(){throw new UnsupportedOperationException();}',
    '  public boolean isMultiZone(){throw new UnsupportedOperationException();}\n  public Entity victim;public Properties getCombatPulse(){return this;}public Entity getVictim(){return victim;}')
OWN['core/game/interaction/InteractionListener.kt'] = OWN['core/game/interaction/InteractionListener.kt'].replace(
    '    fun defineListeners()', '''    fun onUseWith(type: IntType, used: IntArray, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        for (w in with) oracle.Support.listeners["USE|" + type.name + "|" + w] = arrayOf(used, handler)
    }
    fun defineListeners()''')
_ON = '''        oracle.Support.onInterface(componentID, handler)
    }'''
assert _ON in OWN['core/game/interaction/InterfaceListener.kt']
OWN['core/game/interaction/InterfaceListener.kt'] = OWN['core/game/interaction/InterfaceListener.kt'].replace(_ON, _ON + '''
    fun onClose(componentID: Int, handler: (player: Player, component: Component) -> Boolean) {
        oracle.Support.onClose(componentID, handler)
    }''')

OWN['core/game/node/Node.java'] = OWN['core/game/node/Node.java'].replace(
    ' public core.game.node.scenery.Scenery asScenery(){',
    ' public core.game.node.item.Item asItem(){return(core.game.node.item.Item)this;}\n public core.game.node.scenery.Scenery asScenery(){')
# ------------------------------------------------------------------ the staircases
# The unchanged StaircasePlugin (with ClimbPohLadder and BuildDialogue) over these: DialogueInterpreter gains addAction,
# whose actions the case's "action" op runs as the PacketProcessor's ContinueOption with no open dialogue does (the first
# one removed, then handled with the child id).
OWN['core/game/dialogue/DialogueAction.java'] = 'package core.game.dialogue;public interface DialogueAction{void handle(core.game.node.entity.player.Player player,int buttonId);}'
OWN['core/game/dialogue/DialogueInterpreter.java'] = OWN['core/game/dialogue/DialogueInterpreter.java'].replace(
    ' private final Player owner;public DialogueInterpreter(Player p){owner=p;}',
    ' private final Player owner;public DialogueInterpreter(Player p){owner=p;}\n public final java.util.List<DialogueAction> actions=new java.util.ArrayList<>();\n public void addAction(DialogueAction a){oracle.Support.emit("addAction",owner.getName());actions.add(a);}')

# ------------------------------------------------------------------ the seats and the fireplaces
# The unchanged ChairBenchPlugin and FireplacePlugin over these: ForceMovement.run records "forceMovement" (the
# movement itself is agility's, checked by its own corpus); the locks record lockInteractions and
# unlockInteraction; the seat's Pulse(2) is the pulse manager's (ticked by the fixed-order pulser, its stop() run by
# the case's "stopPulses" op, as PulseManager.clear stops the current pulse); the fireplace's Pulse(2, player) is the
# world pulser's.
OWN['core/game/node/entity/impl/ForceMovement.java'] = '''package core.game.node.entity.impl;
import core.game.node.entity.Entity;import core.game.world.map.*;import core.game.world.update.flag.context.Animation;
public class ForceMovement{
 public static final int WALKING_SPEED=10;
 public static final Animation WALK_ANIMATION=Animation.create(819);
 public static ForceMovement run(Entity e,Location start,Location destination,Animation startAnim,Animation animation,Direction direction,int commenceSpeed,int pathSpeed){
  oracle.Support.emit("forceMovement",e.getName(),oracle.Support.coords(start),oracle.Support.coords(destination),startAnim==null?null:startAnim.getId(),animation==null?null:animation.getId(),direction==null?null:direction.name(),commenceSpeed,pathSpeed);
  return null;
 }
}'''
OWN['core/game/node/entity/Entity.java'] = OWN['core/game/node/entity/Entity.java'].replace(
    '  public void unlockMovement(){oracle.Support.emit("unlockMovement",owner.getName());}',
    '''  public void unlockMovement(){oracle.Support.emit("unlockMovement",owner.getName());}
  public void lockInteractions(int ticks){oracle.Support.emit("lockInteractions",owner.getName(),ticks);}
  public void unlockInteraction(){oracle.Support.emit("unlockInteraction",owner.getName());}''')
assert 'lockInteractions' in OWN['core/game/node/entity/Entity.java']
OWN['core/game/node/entity/skill/Skills.java'] = OWN['core/game/node/entity/skill/Skills.java'].replace(
    'public static final int PRAYER=5,', 'public static final int PRAYER=5,FIREMAKING=11,')
assert 'FIREMAKING' in OWN['core/game/node/entity/skill/Skills.java']

# ------------------------------------------------------------------ the bedroom and the combat rings
# The unchanged ShavingStandHandler, WardrobeHandler and CombatRing, and ClockPlugin with its one
# Calendar.getInstance().getTime() redirected to oracle.Support.clock() (the minute the case's "minute" op sets, in the
# default time zone; generate.py inserts the substituted source): sendItemMessage records "itemMessage".
OWN['content/global/skill/construction/decoration/bedroom/ClockPlugin.java'] = '/* ORIGINAL_CLOCK_PLUGIN */'
OWN['core/game/dialogue/DialogueInterpreter.java'] = OWN['core/game/dialogue/DialogueInterpreter.java'].replace(
    ' public static int getDialogueKey(String name){',
    ' public core.game.component.Component sendItemMessage(int id,String... messages){oracle.Support.emit("itemMessage",owner.getName(),id,java.util.Arrays.asList(messages));return null;}\n public static int getDialogueKey(String name){')
assert 'itemMessage' in OWN['core/game/dialogue/DialogueInterpreter.java']

# ------------------------------------------------------------------ the kitchen
# The unchanged AbstractContainer, LarderListener, ShelfListener, BeerBarrelInteraction and StoveInteraction (with
# DialUtils, DialogueTopic and DialogueConst) over these: ContentAPI addItem (the inventory only), freeSlots,
# sendDialogue (splitLines, then the interpreter's sendDialogue, recorded "dialogue") and openDialogue of a
# DialogueFile; secondsToTicks; DialogueFile (player, interpreter, stage, end(), options(); showTopics inserted from
# the original); the DialogueInterpreter's DialogueFile part as the original: open(file) (recorded "openFile", the
# file loaded at START_DIALOGUE, then handle(0, 0)), handle(componentId, buttonId) (END_DIALOGUE closes, recorded
# "closeChatbox"; an active topic sets the stage and, skipping the player, handles again; else the file's
# handle(buttonId - 1)) and close() (recorded "fileClose"); InteractionListener's SCENERY and onUseWith of one item.
OWN['core/api/ContentAPI.kt'] += (
    '@JvmOverloads fun addItem(player: Player, id: Int, amount: Int = 1, container: Container = Container.INVENTORY): Boolean = player.inventory.add(core.game.node.item.Item(id, amount))\n'
    'fun freeSlots(player: Player): Int = player.inventory.freeSlots()\n'
    'fun sendDialogue(player: Player, message: String) { player.dialogueInterpreter.sendDialogue(*splitLines(message)) }\n'
    'fun openDialogue(player: Player, dialogue: Any, vararg args: Any) {\n'
    '    player.dialogueInterpreter.close()\n'
    '    player.dialogueInterpreter.open(dialogue as core.game.dialogue.DialogueFile, *args)\n'
    '}\n')
OWN['core/tools/TickUtils.kt'] += 'fun secondsToTicks(seconds: Int): Int = seconds * 1000 / 600\n'
OWN['core/game/dialogue/DialogueFile.kt'] = '''package core.game.dialogue
import core.game.node.entity.player.Player
import core.tools.START_DIALOGUE
abstract class DialogueFile {
    var player: Player? = null
    var interpreter: DialogueInterpreter? = null
    open var stage = START_DIALOGUE
    abstract fun handle(componentID: Int, buttonID: Int)
    fun load(player: Player, interpreter: DialogueInterpreter): DialogueFile {
        this.player = player
        this.interpreter = interpreter
        interpreter.activeTopics.clear()
        return this
    }
    open fun player(vararg messages: String?): core.game.component.Component? = throw UnsupportedOperationException()
    open fun end() { if (interpreter != null) interpreter!!.close() }
    open fun options(vararg options: String?, title: String = "Select an Option") { interpreter!!.sendOptions(title, *options) }
    open fun getCurrentStage(): Int = stage
    /* ORIGINAL_SHOW_TOPICS */
}
'''
_INTERP = ' public static int getDialogueKey(String name){'
assert _INTERP in OWN['core/game/dialogue/DialogueInterpreter.java']
OWN['core/game/dialogue/DialogueInterpreter.java'] = OWN['core/game/dialogue/DialogueInterpreter.java'].replace(_INTERP, ''' public java.util.ArrayList<Topic<?>> activeTopics=new java.util.ArrayList<>();
 public DialogueFile file;
 public void open(DialogueFile f,Object... args){oracle.Support.emit("openFile",owner.getName(),f.getClass().getName());file=f.load(owner,this);f.setStage(core.tools.DialogueConstKt.START_DIALOGUE);handle(0,0);}
 public void handle(int componentId,int buttonId){
  if(file==null)return;
  if(file.getCurrentStage()==core.tools.DialogueConstKt.END_DIALOGUE){oracle.Support.emit("closeChatbox",owner.getName());close();return;}
  if(!activeTopics.isEmpty()&&buttonId>=2){
   Topic<?> topic=activeTopics.get(buttonId-2);
   if(!topic.getSkipPlayer())throw new UnsupportedOperationException();
   if(topic.getToStage() instanceof Integer)file.setStage((Integer)topic.getToStage());
   activeTopics.clear();
   if(topic.getSkipPlayer())handle(componentId,buttonId);
   return;
  }
  file.handle(componentId,buttonId-1);
 }
 public boolean close(){if(file!=null){file=null;oracle.Support.emit("fileClose",owner.getName());}activeTopics.clear();return true;}
 /** The EmptyPlugin of a DialogueFile topic's loadFile: no case's topic leads to a file. */
 public static class FilePlugin{public void loadFile(DialogueFile f){throw new UnsupportedOperationException();}}
 public FilePlugin getDialogue(){return new FilePlugin();}
''' + _INTERP)
OWN['core/game/interaction/InteractionListener.kt'] = OWN['core/game/interaction/InteractionListener.kt'].replace(
    '    fun defineListeners()', '''    val SCENERY: IntType get() = IntType.SCENERY
    fun onUseWith(type: IntType, used: Int, vararg with: Int, handler: (player: Player, used: Node, with: Node) -> Boolean) {
        onUseWith(type, intArrayOf(used), *with, handler = handler)
    }
    fun defineListeners()''', 1)
assert 'val SCENERY' in OWN['core/game/interaction/InteractionListener.kt']

# ------------------------------------------------------------------ the costume room and the bookcases
# The unchanged StorageOptionPlugin, StorageInterface, Storable, StorableFamily, StorageContainer and StorageState
# over these: ContentAPI storeBookInHouse, setInterfaceText, setComponentVisibility, sendDialogueOptions and
# addDialogueAction inserted from the original; getItemName is "item <id>" without a record (Storable's set names are
# read once, at its class initialisation); packetDispatch.sendInterfaceConfig records "interfaceConfig"; the player
# keeps a StorageState (getPOHStorageState); Quests gains the books' quests and isQuestComplete answers
# "quest<NAME>" (else "desertTreasure", as before); a Long attribute value is written {long=<value>}.
OWN['core/api/ContentAPI.kt'] = OWN['core/api/ContentAPI.kt'].replace(
    'import core.tools.Log\n', 'import core.tools.Log\nimport core.game.node.Node\nimport org.rs09.consts.Items\n'
    'import content.global.skill.construction.decoration.pohstorage.StorageInterface\n'
    'import content.global.skill.construction.decoration.pohstorage.StorableFamily\n', 1).replace(
    'oracle.Support.answer("desertTreasure", false)',
    'oracle.Support.answer("quest" + quest.name, oracle.Support.answer("desertTreasure", false))') + (
    '/* ORIGINAL_STORE_BOOK */\n/* ORIGINAL_STORE_BOOK_NODE */\n/* ORIGINAL_SET_INTERFACE_TEXT */\n'
    '/* ORIGINAL_SET_COMPONENT_VISIBILITY */\n/* ORIGINAL_SEND_DIALOGUE_OPTIONS */\n/* ORIGINAL_ADD_DIALOGUE_ACTION */\n'
    'fun getItemName(id: Int): String = "item " + id\n')
assert 'quest" + quest.name' in OWN['core/api/ContentAPI.kt']
_SEND_MESSAGE = '  public void sendMessage(String m){oracle.Support.emit("message",owner.getName(),m);}'
assert _SEND_MESSAGE in OWN['core/game/node/entity/player/Player.java']
OWN['core/game/node/entity/player/Player.java'] = OWN['core/game/node/entity/player/Player.java'].replace(
    _SEND_MESSAGE, _SEND_MESSAGE + '\n  public void sendInterfaceConfig(int iface,int child,boolean hide){oracle.Support.emit("interfaceConfig",owner.getName(),iface,child,hide);}').replace(
    ' public oracle.Bank getBank(){return bankModel;}', ''' private content.global.skill.construction.decoration.pohstorage.StorageState pohStorage;
 public content.global.skill.construction.decoration.pohstorage.StorageState getPOHStorageState(){if(pohStorage==null)pohStorage=new content.global.skill.construction.decoration.pohstorage.StorageState(this);return pohStorage;}
 public oracle.Bank getBank(){return bankModel;}''', 1)
assert 'getPOHStorageState' in OWN['core/game/node/entity/player/Player.java']
# Storable's companion (hasStorable and the like, which nothing in the corpus calls) reads the containers' toArray().
_TO_ARRAY = ' public core.game.node.item.Item[] toArray(){throw new UnsupportedOperationException();}\n'
OWN['core/game/node/entity/player/Player.java'] = OWN['core/game/node/entity/player/Player.java'].replace(
    ' public static class Holder{', ' public static class Holder{' + _TO_ARRAY, 1)
OWN['oracle/Bank.java'] = OWN['oracle/Bank.java'].replace(' public Bank(core.game.node.entity.player.Player p){owner=p;}', ' public Bank(core.game.node.entity.player.Player p){owner=p;}\n' + _TO_ARRAY, 1)
OWN['oracle/Inventory.java'] = OWN['oracle/Inventory.java'].replace(' public int freeSlots(){', _TO_ARRAY + ' public int freeSlots(){', 1)
for _k in ['core/game/node/entity/player/Player.java', 'oracle/Bank.java', 'oracle/Inventory.java']:
    assert 'toArray' in OWN[_k], _k
OWN['content/data/Quests.java'] = OWN['content/data/Quests.java'].replace('DESERT_TREASURE}', 'DESERT_TREASURE,BETWEEN_A_ROCK,CABIN_FEVER,COLD_WAR,DEALING_WITH_SCABARAS,DWARF_CANNON,EAGLES_PEAK,ELEMENTAL_WORKSHOP_I,ELEMENTAL_WORKSHOP_II,HORROR_FROM_THE_DEEP,ICTHLARINS_LITTLE_HELPER,IN_AID_OF_THE_MYREQUE,LEGENDS_QUEST,LUNAR_DIPLOMACY,MAKING_HISTORY,MEETING_HISTORY,MOURNINGS_END_PART_I,MOURNINGS_END_PART_II,MY_ARMS_BIG_ADVENTURE,OBSERVATORY_QUEST,RATCATCHERS,REGICIDE,ROVING_ELVES,ROYAL_TROUBLE,SHADES_OF_MORTTON,SHADOW_OF_THE_STORM,SWAN_SONG,THE_DIG_SITE,THE_EYES_OF_GLOUPHRIE,THE_GOLEM,THE_GREAT_BRAIN_ROBBERY,THE_PATH_OF_GLOUPHRIE,THRONE_OF_MISCELLANIA,TOKTZ_KET_DILL,UNDERGROUND_PASS,WATERFALL_QUEST,WHAT_LIES_BELOW,WITCHS_HOUSE}')

# ------------------------------------------------------------------ the quest and skill halls
# The unchanged MountedGlory and MountedCockatriceHead over these: ZoneMonitor.teleport records "zoneTeleport" (type,
# item, the answer) and answers the case's "teleport" (true); ContentAPI visualize records "visualize" (animation,
# graphics id, height, delay), playGlobalAudio records "globalAudio" (location, id, delay, loops, radius), teleport is
# the original's INSTANT branch (the teleport location set); Graphics gains the three-argument constructor;
# EnchantedJewellery holds the amulet of glory's options and locations (the original values) and its use records
# "jewelleryUse"; EnchantedJewelleryDialogueFile is a stand-in with the original's handle (the options, then end() and
# use(player, item, buttonID - 1, isEquipped)), its construction recorded "jewelleryFile"; DialogueFile gains
# npc(id, expression, ...) (the player's interpreter's sendDialogues of an id, recorded "npcDialogue"),
# player(expression, ...) (recorded "dialogues"), npcl(id, expression, msg) and playerl(expression, msg) over
# splitLines; Repository.players is the case's players in name order.
OWN['core/game/world/map/zone/ZoneMonitor.java'] = BASE['core/game/world/map/zone/ZoneMonitor.java'].replace(
    ' public ZoneMonitor(core.game.node.entity.Entity e){owner=e;}',
    ' public ZoneMonitor(core.game.node.entity.Entity e){owner=e;}\n'
    ' public boolean teleport(int type,core.game.node.Node node){Boolean ok=oracle.Support.answer("teleport",true);oracle.Support.emit("zoneTeleport",owner.getName(),type,node instanceof core.game.node.item.Item?((core.game.node.item.Item)node).getId():null,ok);return ok;}', 1)
assert 'zoneTeleport' in OWN['core/game/world/map/zone/ZoneMonitor.java']
OWN['core/game/interaction/InteractionListener.kt'] = OWN['core/game/interaction/InteractionListener.kt'].replace(
    '    fun defineListeners()',
    '    fun on(id: Int, type: IntType, vararg option: String, handler: (player: Player, node: Node) -> Boolean) =\n'
    '        on(intArrayOf(id), type, *option, handler = handler)\n'
    '    fun defineListeners()', 1)
assert 'intArrayOf(id)' in OWN['core/game/interaction/InteractionListener.kt']
OWN['core/game/world/repository/Repository.java'] = BASE['core/game/world/repository/Repository.java'].replace(
    'public class Repository{', 'public class Repository{public static final java.util.List<core.game.node.entity.player.Player> players=oracle.Support.PLAYER_LIST;', 1)
assert 'PLAYER_LIST' in OWN['core/game/world/repository/Repository.java']
OWN['core/api/ContentAPI.kt'] += (
    'fun <A, G> visualize(entity: Entity, anim: A, gfx: G) {\n'
    '    val a = anim as core.game.world.update.flag.context.Animation\n'
    '    val g = gfx as core.game.world.update.flag.context.Graphics\n'
    '    oracle.Support.emit("visualize", entity.name, a.id, g.id, g.height, g.delay)\n'
    '}\n'
    '@JvmOverloads fun playGlobalAudio(location: Location, id: Int, delay: Int = 0, loops: Int = 1, radius: Int = 8) =\n'
    '    oracle.Support.emit("globalAudio", oracle.Support.coords(location), id, delay, loops, radius)\n'
    'fun teleport(entity: Entity, loc: Location): Boolean { entity.properties.teleportLocation = loc; return true }\n')
OWN['core/game/world/update/flag/context/Graphics.java'] = OWN['core/game/world/update/flag/context/Graphics.java'].replace(
    'public Graphics(int id){graphicsId=id;}',
    'public Graphics(int id){graphicsId=id;}public int height,delay;public Graphics(int id,int height,int delay){graphicsId=id;this.height=height;this.delay=delay;}public int getHeight(){return height;}public int getDelay(){return delay;}', 1)
assert 'getHeight' in OWN['core/game/world/update/flag/context/Graphics.java']
OWN['content/data/EnchantedJewellery.kt'] = """package content.data
import core.game.node.entity.player.Player
import core.game.node.item.Item
import core.game.world.map.Location
enum class EnchantedJewellery(val options: Array<String>, val locations: Array<Location>) {
    AMULET_OF_GLORY(
        arrayOf("Edgeville", "Karamja", "Draynor Village", "Al Kharid", "Nowhere"),
        arrayOf(Location.create(3087, 3495, 0), Location.create(2919, 3175, 0), Location.create(3104, 3249, 0), Location.create(3292, 3175, 0)));
    fun use(player: Player, item: Item, buttonID: Int, isEquipped: Boolean) {
        oracle.Support.emit("jewelleryUse", player.name, name, item.id, buttonID, isEquipped)
    }
}
"""
OWN['content/global/handlers/item/EnchantedJewelleryListener.kt'] = """package content.global.handlers.item
import content.data.EnchantedJewellery
import core.game.dialogue.DialogueFile
import core.game.node.item.Item
import core.tools.START_DIALOGUE
class EnchantedJewelleryListener {
    class EnchantedJewelleryDialogueFile(val jewellery: EnchantedJewellery, val item: Item, val replace: Boolean, val isEquipped: Boolean) : DialogueFile() {
        init { oracle.Support.emit("jewelleryFile", jewellery.name, item.id, replace, isEquipped) }
        override fun handle(componentID: Int, buttonID: Int) {
            when (stage) {
                START_DIALOGUE -> {
                    interpreter!!.sendOptions("Where would you like to teleport to?", *jewellery.options)
                    stage++
                }
                1 -> end().also { jewellery.use(player!!, item, buttonID - 1, isEquipped) }
            }
        }
    }
}
"""
_FILE_END = '    open fun end() { if (interpreter != null) interpreter!!.close() }\n'
assert _FILE_END in OWN['core/game/dialogue/DialogueFile.kt']
OWN['core/game/dialogue/DialogueFile.kt'] = OWN['core/game/dialogue/DialogueFile.kt'].replace(_FILE_END, _FILE_END + (
    '    open fun npc(id: Int, expression: FacialExpression?, vararg messages: String?): core.game.component.Component? {\n'
    '        player!!.dialogueInterpreter.sendDialogues(id, expression, *messages)\n'
    '        return null\n'
    '    }\n'
    '    open fun player(expression: FacialExpression?, vararg messages: String?): core.game.component.Component? = interpreter!!.sendDialogues(player, expression, *messages)\n'
    '    open fun npcl(id: Int, expr: FacialExpression?, msg: String?): core.game.component.Component? = npc(id, expr, *core.api.splitLines(msg!!))\n'
    '    open fun playerl(expr: FacialExpression?, msg: String?): core.game.component.Component? = player(expr, *core.api.splitLines(msg!!))\n'), 1)

# ------------------------------------------------------------------ the workshop's benches
# The unchanged ToolsPlugin, ClockmakersBenchPlugin, ArmourStand (with RepairItem and BarrowsEquipment) and EaselListener
# (with HeraldicProduct) over these: NodeUsageEvent gains getUsed (the used item); SirReniteeDialogueFile is its companion's ATTRIBUTE_CREST alone; ContentAPI gains
# hasLevelDyn, Int.asItem and openDialogue of a dialogue key (the interpreter's close, then open(key, args)); Skills
# gains CRAFTING and SMITHING; Item.getCharge is a new item's 1000 (the model keeps no charge).
OWN['content/region/asgarnia/falador/dialogue/SirReniteeDialogueFile.kt'] = (
    'package content.region.asgarnia.falador.dialogue\n'
    'class SirReniteeDialogueFile {\n'
    '    companion object {\n'
    '        const val ATTRIBUTE_CREST = "/save:sir-renitee-assigned-crest"\n'
    '    }\n'
    '}\n')
_USED = 'public Item getUsedItem(){return used;}'
assert _USED in OWN['core/game/interaction/NodeUsageEvent.java']
OWN['core/game/interaction/NodeUsageEvent.java'] = OWN['core/game/interaction/NodeUsageEvent.java'].replace(
    _USED, _USED + 'public Item getUsed(){return used;}', 1)
_OPEN = '    player.dialogueInterpreter.open(dialogue as core.game.dialogue.DialogueFile, *args)\n'
assert _OPEN in OWN['core/api/ContentAPI.kt']
OWN['core/api/ContentAPI.kt'] = OWN['core/api/ContentAPI.kt'].replace(_OPEN, (
    '    if (dialogue is Int) { player.dialogueInterpreter.open(dialogue, *args); return }\n' + _OPEN), 1) + (
    'fun hasLevelDyn(player: Player, skill: Int, level: Int): Boolean = player.skills.getLevel(skill) >= level\n'
    'fun Int.asItem(): core.game.node.item.Item = core.game.node.item.Item(this)\n')
assert 'CONSTRUCTION=22;' in OWN['core/game/node/entity/skill/Skills.java']
OWN['core/game/node/entity/skill/Skills.java'] = OWN['core/game/node/entity/skill/Skills.java'].replace(
    'CONSTRUCTION=22;', 'CONSTRUCTION=22,CRAFTING=12,SMITHING=13;', 1)
_NAME = ' public String getName(){return "item "+itemId;}'
assert _NAME in OWN['core/game/node/item/Item.java']
OWN['core/game/node/item/Item.java'] = OWN['core/game/node/item/Item.java'].replace(
    _NAME, _NAME + '\n public int getCharge(){return 1000;}', 1)

# ------------------------------------------------------------------ the town portals
# The unchanged PortalOptionPlugin (with its PortalDialogue) over these: ContentAPI sendInputDialogue records "input"
# (the player, numeric, the prompt) and keeps the handler for the case's "input" op; Repository.getPlayerByName is the
# case's player of the lower-cased name, spaces to underscores.
OWN['core/api/ContentAPI.kt'] += (
    'fun sendInputDialogue(player: Player, numeric: Boolean, prompt: String, handler: (value: Any) -> Unit) {\n'
    '    oracle.Support.emit("input", player.name, numeric, prompt)\n'
    '    oracle.Support.inputHandler = handler\n'
    '}\n')
_REPOSITORY = 'public class Repository{'
assert _REPOSITORY in OWN['core/game/world/repository/Repository.java']
OWN['core/game/world/repository/Repository.java'] = OWN['core/game/world/repository/Repository.java'].replace(
    _REPOSITORY, _REPOSITORY + 'public static core.game.node.entity.player.Player getPlayerByName(String name)'
    '{return name==null?null:oracle.Support.playerNamed(name.toLowerCase().replace(" ","_"));}', 1)

# ------------------------------------------------------------------ the guide book
# The unchanged ConstructionGuideBook over these: GameSettings gains isBeta (false unless the case sets it).
_SETTINGS = 'class GameSettings(var name: String, var isDevMode: Boolean)'
assert 'core/game/world/GameWorld.kt' not in OWN and _SETTINGS in BASE['core/game/world/GameWorld.kt']
OWN['core/game/world/GameWorld.kt'] = BASE['core/game/world/GameWorld.kt'].replace(
    _SETTINGS, _SETTINGS + ' { var isBeta: Boolean = false }', 1)

_ADD = ' public boolean add(Item i){'
assert 'oracle/Inventory.java' in OWN and _ADD in OWN['oracle/Inventory.java']
# Container.add(item, player): the model's add (the beta resources are never added: no case is a dev-mode beta world).
OWN['oracle/Inventory.java'] = OWN['oracle/Inventory.java'].replace(
    _ADD, ' public boolean add(Item i,core.game.node.entity.player.Player p){return add(i);}\n' + _ADD, 1)

ADAPTERS = {k: v for k, v in BASE.items() if k not in DROPPED}
ADAPTERS.update(OWN)
