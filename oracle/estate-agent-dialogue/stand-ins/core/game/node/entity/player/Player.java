// The estate agent's overlay of the kit Player: the same members, plus getHouseManager() (an unrecorded getter of
// the player's HouseManager stand-in, as getInventory is), hasItem(item) with the original body, and getLocation
// answering the case world's "at" ([x, y, z]) when it is given (Lumbridge otherwise, null with "noLocation").
// Replaces the dialogue-dsl Player stand-in for content ports: the same members, plus the banks (the primary,
// the secondary, and getBank's active one: the secondary when the case sets "useSecondaryBank") and equipment
// (Containers of their own kind), Skills, SavedData, and what the Lumbridge skill tutors and the Lumbridge Guide
// read: getIronmanManager(), isStaff(), getProperties() and getAchievementDiaryManager(). Like getInventory, these
// getters are not recorded (the original's getBank picks the active bank: the case has one); the calls on what
// they return are, and isStaff's own call is.
package core.game.node.entity.player;
import core.game.node.item.Item;
import oracle.Rec;import java.util.*;
import core.game.node.entity.player.link.*;import core.game.dialogue.DialogueInterpreter;import core.game.event.Event;import core.game.event.EventHook;import core.game.world.map.Location;
public class Player extends core.game.node.entity.Entity {
 public final int oid;private PacketDispatch dispatch;private InterfaceManager manager;private DialogueInterpreter interpreter;
 private String username;private boolean male=true;private final Map<String,Object> attributes=new TreeMap<>();
 public Location rawLocation=new Location(3222,3218,0);
 private final core.game.container.Container inventory,bank,bankSecondary,equipment;private final QuestRepository quests;
 private final core.game.node.entity.skill.Skills skills;private final SavedData savedData;private final IronmanManager ironman;
 private final core.game.node.entity.impl.Properties properties;private final core.game.node.entity.player.link.diary.AchievementDiaryManager diaries;
 public Player(int oid){this.oid=oid;this.username="Player"+oid;inventory=new core.game.container.Container(oid,"inventory");bank=new core.game.container.Container(oid,"bank");bankSecondary=new core.game.container.Container(oid,"bankSecondary");equipment=new core.game.container.Container(oid,"equipment");quests=new QuestRepository(oid);savedData=new SavedData(oid);
  skills=new core.game.node.entity.skill.Skills(oid);ironman=new IronmanManager(oid);properties=new core.game.node.entity.impl.Properties(oid);
  diaries=new core.game.node.entity.player.link.diary.AchievementDiaryManager(oid);}
 public void raw(PacketDispatch d,InterfaceManager m,DialogueInterpreter i){dispatch=d;manager=m;interpreter=i;}
 public void rawMale(boolean b){male=b;}
 public Map<String,Object> rawAttributes(){return attributes;}
 public int oid(){return oid;}
 public int getId(){Rec.emit("playerId",oid);return 0;}
 public PacketDispatch getPacketDispatch(){Rec.emit("dispatch",oid);return dispatch;}
 public InterfaceManager getInterfaceManager(){Rec.emit("manager",oid);return manager;}
 public DialogueInterpreter getDialogueInterpreter(){Rec.emit("interpreter",oid);return interpreter;}
 public String getUsername(){Rec.emit("username",oid);return username;}
 public boolean isMale(){Rec.emit("male",oid);return male;}
 public boolean isDebug(){Rec.emit("isDebug",oid);return false;}
 public Location getLocation(){Rec.emit("location",oid);Object at=oracle.Oracle.worldValue("at");if(at instanceof java.util.List&&rawLocation!=null){java.util.List<?> a=(java.util.List<?>)at;return new Location(Rec.n(a.get(0)),Rec.n(a.get(1)),Rec.n(a.get(2)));}return rawLocation;}
 public core.game.container.Container getInventory(){return inventory;}
 public QuestRepository getQuestRepository(){return quests;}
 public core.game.container.Container getBank(){return Boolean.TRUE.equals(oracle.Oracle.worldValue("useSecondaryBank"))?bankSecondary:bank;}
 public core.game.container.Container getBankPrimary(){return bank;}
 public core.game.container.Container getBankSecondary(){return bankSecondary;}
 public core.game.container.Container getEquipment(){return equipment;}
 public core.game.node.entity.skill.Skills getSkills(){return skills;}
 public SavedData getSavedData(){return savedData;}
 public IronmanManager getIronmanManager(){return ironman;}
 public core.game.node.entity.impl.Properties getProperties(){return properties;}
 public core.game.node.entity.player.link.diary.AchievementDiaryManager getAchievementDiaryManager(){return diaries;}
 private content.global.skill.construction.HouseManager house;
 public content.global.skill.construction.HouseManager getHouseManager(){if(house==null)house=new content.global.skill.construction.HouseManager(oid);return house;}
 /* ORIGINAL_METHOD core/game/node/entity/player/Player.java :: public boolean hasItem(Item item) */
 /** {@code getDetails().getRights() != Rights.REGULAR_PLAYER}: the world's {@code staff}. */
 public boolean isStaff(){Rec.emit("isStaff",oid);return oracle.Oracle.worldFlag("staff");}
 public void sendMessage(String s){Rec.emit("message",oid,Rec.units(s));}
 public void debug(String s){Rec.emit("debug",oid,Rec.units(s));}
 public void setAttribute(String key,Object value){Rec.emit("setAttribute",oid,key,oracle.Describe.value(value));attributes.put(key,value);}
 public void removeAttribute(String key){Rec.emit("removeAttribute",oid,key);attributes.remove(key);}
 // The Entity calls content makes on a player, recorded with its oid (Entity.sendChat, animate, graphics,
 // visualize, getAnimator().forceAnimation); each answers true, as the original's masks accept an update.
 public boolean sendChat(String s){Rec.emit("sendChat",oid,s);return true;}
 public boolean animate(core.game.world.update.flag.context.Animation a){Rec.emit("animate",oid,a==null?null:a.rec());return true;}
 public boolean graphics(core.game.world.update.flag.context.Graphics g){Rec.emit("graphics",oid,g==null?null:g.rec());return true;}
 public boolean visualize(core.game.world.update.flag.context.Animation a,core.game.world.update.flag.context.Graphics g){Rec.emit("visualize",oid,a==null?null:a.rec(),g==null?null:g.rec());return true;}
 public core.game.node.entity.impl.Animator getAnimator(){return new core.game.node.entity.impl.Animator(oid);}
 @SuppressWarnings("unchecked") public <T> T getAttribute(String key,T fail){Rec.emit("getAttribute",oid,key);Object v=attributes.get(key);return v==null?fail:(T)v;}
 @Override public void dispatch(Event e){Rec.emit("event",oid,oracle.Describe.event(e));super.dispatch(e);}
 @Override public void hook(Class<?> event,EventHook hook){Rec.emit("hook",oid,event.getSimpleName());super.hook(event,hook);}
 @Override public void unhook(EventHook hook){Rec.emit("unhook",oid);super.unhook(hook);}
}
