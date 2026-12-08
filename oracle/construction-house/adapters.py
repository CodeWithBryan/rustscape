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
fun log(origin: Class<*>, type: Log, message: String) = oracle.Support.emit("log", type.name, message)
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
 public Holder getInventory(){throw new UnsupportedOperationException();}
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
 }
 public static class Dispatch{
  private final Player owner;Dispatch(Player p){owner=p;}
  public void sendMessage(String m){oracle.Support.emit("message",owner.getName(),m);}
 }
 public static class Interpreter{
  private final Player owner;Interpreter(Player p){owner=p;}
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

ADAPTERS = {k: v for k, v in BASE.items() if k not in DROPPED}
ADAPTERS.update(OWN)
