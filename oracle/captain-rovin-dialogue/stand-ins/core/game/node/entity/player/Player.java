// The quest kit's Player (oracle/quest-kit): the content kit's Player (oracle/content-kit/stand-ins) with the
// original QuestRepository in place of the dialogue-dsl stub. The repository is made at its first use: the case's
// quest classes (world "questClasses") are registered first through ClassScanner's QUEST branch (original text),
// as the original registers every quest at start-up before any player exists, then `new QuestRepository(player)`
// and the case's saved stages (world "questStages": index -> stage). removeAttribute is recorded as
// "removeAttribute" (common-verbs' name); getName answers the username unrecorded. The banks, equipment and the
// recorded Entity calls are the content kit's Player's (getBank the active bank, getBankPrimary, getBankSecondary;
// sendChat, animate, graphics, visualize, getAnimator). lock(ticks) is recorded as "lock" (Sedridor's teleport
// of the lost package). getAttribute(key), Entity's one-argument form, records as getAttribute(key, fail) does.
// getImpactHandler is the content kit's ImpactHandler (PriestInPerilOptionPlugin). getLocation answers the case's "at"
// and getExtension/addExtension are recorded (Ernest the Chicken's manor). getFamiliarManager and
// getPulseManager are the content kit's FamiliarManager and PulseManager (Gertrude's Cat).
package core.game.node.entity.player;
import oracle.Rec;import core.game.node.item.Item;import java.util.*;
import core.game.node.entity.player.link.*;import core.game.dialogue.DialogueInterpreter;import core.game.event.Event;import core.game.event.EventHook;import core.game.world.map.Location;
public class Player extends core.game.node.entity.Entity {
 public final int oid;private PacketDispatch dispatch;private InterfaceManager manager;private DialogueInterpreter interpreter;
 private String username;private boolean male=true;private final Map<String,Object> attributeMap=new TreeMap<>();
 public Location rawLocation=new Location(3222,3218,0);
 private final core.game.container.Container inventory,bank,bankSecondary,equipment;private core.game.node.entity.player.link.quest.QuestRepository quests;private static boolean registered;
 private final core.game.node.entity.skill.Skills skills;private final SavedData savedData;private final IronmanManager ironman;
 private final core.game.node.entity.impl.Properties properties;private final core.game.node.entity.player.link.diary.AchievementDiaryManager diaries;
 public Player(int oid){this.oid=oid;this.username="Player"+oid;inventory=new core.game.container.Container(oid,"inventory");bank=new core.game.container.Container(oid,"bank");bankSecondary=new core.game.container.Container(oid,"bankSecondary");equipment=new core.game.container.Container(oid,"equipment");registered=false;savedData=new SavedData(oid);
  skills=new core.game.node.entity.skill.Skills(oid);ironman=new IronmanManager(oid);properties=new core.game.node.entity.impl.Properties(oid);
  diaries=new core.game.node.entity.player.link.diary.AchievementDiaryManager(oid);
  // The case's quest classes initialised first, as the original's start-up does before any player exists: the
  // components their static fields make (DragonSlayer's MAP_COMPONENT) are made once a JVM, in whichever case first
  // touches the class, so they are left out of the case's components (Component.all). A class that fails here
  // fails again at its registration, which records it.
  Object classes=oracle.Oracle.worldValue("questClasses");
  if(classes!=null)for(Object name:(java.util.List)classes){int made=core.game.component.Component.all.size();
   try{Class.forName((String)name);}catch(Throwable e){}
   core.game.component.Component.all.subList(made,core.game.component.Component.all.size()).clear();}}
 public void raw(PacketDispatch d,InterfaceManager m,DialogueInterpreter i){dispatch=d;manager=m;interpreter=i;}
 public void rawMale(boolean b){male=b;}
 public Map<String,Object> rawAttributes(){return attributeMap;}
 public int oid(){return oid;}
 public int getId(){Rec.emit("playerId",oid);return 0;}
 public PacketDispatch getPacketDispatch(){Rec.emit("dispatch",oid);return dispatch;}
 public InterfaceManager getInterfaceManager(){Rec.emit("manager",oid);return manager;}
 public DialogueInterpreter getDialogueInterpreter(){Rec.emit("interpreter",oid);return interpreter;}
 public String getUsername(){Rec.emit("username",oid);return username;}
 public boolean isMale(){Rec.emit("male",oid);return male;}
 public boolean isDebug(){Rec.emit("isDebug",oid);return false;}
 /** getLocation(): recorded "location", the case's "at" ([x, y, z], as the estate agent's overlay) when set. */
 public Location getLocation(){Rec.emit("location",oid);Object at=oracle.Oracle.worldValue("at");if(at instanceof java.util.List&&rawLocation!=null){java.util.List<?> a=(java.util.List<?>)at;return new Location(Rec.n(a.get(0)),Rec.n(a.get(1)),Rec.n(a.get(2)));}return rawLocation;}
 /** Entity's extensions (ErnestTheChickenPlugin's LeverCacheExtension): getExtension(class) recorded as "getExtension"
  *  and addExtension(class, object) as "addExtension", each with the oid and the class's simple name. */
 private final Map<Class<?>,Object> extensions=new HashMap<>();
 @SuppressWarnings("unchecked") public <T> T getExtension(Class<?> clazz){Rec.emit("getExtension",oid,clazz.getSimpleName());return (T)extensions.get(clazz);}
 public void addExtension(Class<?> clazz,Object object){Rec.emit("addExtension",oid,clazz.getSimpleName());extensions.put(clazz,object);}
 public core.game.container.Container getInventory(){return inventory;}
 public core.game.node.entity.player.link.quest.QuestRepository getQuestRepository(){
  if(quests==null){
   if(!registered){registered=true;((java.util.Map)core.game.node.entity.player.link.quest.QuestRepository.getQuests()).clear();
    Object classes=oracle.Oracle.worldValue("questClasses");
    if(classes!=null)for(Object name:(java.util.List)classes){
     try{core.plugin.Plugin plugin=(core.plugin.Plugin)Class.forName((String)name).getDeclaredConstructor().newInstance();
      // ClassScanner.kt's QUEST branch: plugin.newInstance(null), then QuestRepository.register(plugin as Quest).
      plugin.newInstance(null);core.game.node.entity.player.link.quest.QuestRepository.register((core.game.node.entity.player.link.quest.Quest)plugin);
     }catch(Throwable e){Rec.emit("printStackTrace",String.valueOf(e));}}
    // A quest the original registers whose class this corpus does not compile: its constructor values only
    // (world "questDefinitions": [constant, index, buttonId, questPoints, configs...]), every member the base's.
    Object defs=oracle.Oracle.worldValue("questDefinitions");
    if(defs!=null)for(Object d:(java.util.List)defs){java.util.List l=(java.util.List)d;int[] configs=new int[l.size()-4];
     for(int i=0;i<configs.length;i++)configs[i]=Rec.n(l.get(4+i));
     core.game.node.entity.player.link.quest.QuestRepository.register(new Registered(content.data.Quests.valueOf((String)l.get(0)),Rec.n(l.get(1)),Rec.n(l.get(2)),Rec.n(l.get(3)),configs));}}
   quests=new core.game.node.entity.player.link.quest.QuestRepository(this);
   Object stages=oracle.Oracle.worldValue("questStages");
   if(stages!=null)for(Object e:((java.util.Map)stages).entrySet()){java.util.Map.Entry en=(java.util.Map.Entry)e;quests.getQuestList().put(Integer.parseInt((String)en.getKey()),Rec.n(en.getValue()));}
   // The case's quest points (world "questPoints", default 0), as a loaded save holds them.
   Object points=oracle.Oracle.worldValue("questPoints");
   if(points!=null)quests.incrementPoints(Rec.n(points));
  }
  return quests;}
 public String getName(){return username;}
 public void removeAttribute(String key){Rec.emit("removeAttribute",oid,key);attributeMap.remove(key);}
 public core.game.container.Container getBank(){return Boolean.TRUE.equals(oracle.Oracle.worldValue("useSecondaryBank"))?bankSecondary:bank;}
 public core.game.container.Container getBankPrimary(){return bank;}
 public core.game.container.Container getBankSecondary(){return bankSecondary;}
 public core.game.container.Container getEquipment(){return equipment;}
 public core.game.node.entity.skill.Skills getSkills(){return skills;}
 /** getFamiliarManager() and getPulseManager(): the content kit's FamiliarManager and PulseManager (GertrudeDialogue,
  * GertrudesCatDialogue), unrecorded getters. */
 public content.global.skill.summoning.familiar.FamiliarManager getFamiliarManager(){return new content.global.skill.summoning.familiar.FamiliarManager(oid);}
 public core.game.node.entity.impl.PulseManager getPulseManager(){return new core.game.node.entity.impl.PulseManager(oid);}
 public SavedData getSavedData(){return savedData;}
 public IronmanManager getIronmanManager(){return ironman;}
 public core.game.node.entity.impl.Properties getProperties(){return properties;}
 /** getImpactHandler(): unrecorded, the recorded handleImpact is the kit's ImpactHandler's. */
 public core.game.node.entity.combat.ImpactHandler getImpactHandler(){return new core.game.node.entity.combat.ImpactHandler(oid);}
 public core.game.node.entity.player.link.diary.AchievementDiaryManager getAchievementDiaryManager(){return diaries;}
 /** {@code getDetails().getRights() != Rights.REGULAR_PLAYER}: the world's {@code staff}. */
 public boolean isStaff(){Rec.emit("isStaff",oid);return oracle.Oracle.worldFlag("staff");}
 /** Entity.lock(ticks): recorded as "lock" with the ticks. */
 public void lock(int ticks){Rec.emit("lock",oid,ticks);}
 /** Entity.lock() (recorded "lockForever") and unlock() (recorded "unlock", as the quest kit's native Player
  *  records ErnestTheChicken.finish's). */
 public void lock(){Rec.emit("lockForever",oid);}
 public void unlock(){Rec.emit("unlock",oid);}
 public void sendMessage(String s){Rec.emit("message",oid,Rec.units(s));}
 public void debug(String s){Rec.emit("debug",oid,Rec.units(s));}
 /** GameAttributes.setAttribute: a "/save:" key is stored without the prefix (and marked saved). */
 public void setAttribute(String key,Object value){Rec.emit("setAttribute",oid,key,oracle.Describe.value(value));attributeMap.put(key.startsWith("/save:")?key.substring(6):key,value);}
 // The Entity calls content makes on a player, as the content kit's Player records them.
 public boolean sendChat(String s){Rec.emit("sendChat",oid,s);return true;}
 public boolean animate(core.game.world.update.flag.context.Animation a){Rec.emit("animate",oid,a==null?null:a.rec());return true;}
 public boolean graphics(core.game.world.update.flag.context.Graphics g){Rec.emit("graphics",oid,g==null?null:g.rec());return true;}
 public boolean visualize(core.game.world.update.flag.context.Animation a,core.game.world.update.flag.context.Graphics g){Rec.emit("visualize",oid,a==null?null:a.rec(),g==null?null:g.rec());return true;}
 public core.game.node.entity.impl.Animator getAnimator(){return new core.game.node.entity.impl.Animator(oid);}
 /** Entity.getAttribute(key): recorded as getAttribute(key, fail) is; null when nothing is stored. */
 @SuppressWarnings("unchecked") public <T> T getAttribute(String key){Rec.emit("getAttribute",oid,key);return (T)attributeMap.get(key);}
 @SuppressWarnings("unchecked") public <T> T getAttribute(String key,T fail){Rec.emit("getAttribute",oid,key);Object v=attributeMap.get(key);return v==null?fail:(T)v;}
 @Override public void dispatch(Event e){Rec.emit("event",oid,oracle.Describe.event(e));super.dispatch(e);}
 @Override public void hook(Class<?> event,EventHook hook){Rec.emit("hook",oid,event.getSimpleName());super.hook(event,hook);}
 @Override public void unhook(EventHook hook){Rec.emit("unhook",oid);super.unhook(hook);}
 /** player.getGameAttributes(): the GameAttributes object over the same attributes, its calls recorded under their
  * own names ("gameAttribute", "gameSetAttribute", "gameRemoveAttribute"; Entity's removeAttribute also dispatches an
  * event). A "/save:" key is stored and read without its prefix, as GameAttributes does. */
 public final class GameAttributes {
  @SuppressWarnings("unchecked") public <T> T getAttribute(String key,T fail){Rec.emit("gameAttribute",oid,key);Object v=attributeMap.get(key.replace("/save:",""));return v==null?fail:(T)v;}
  public void setAttribute(String key,Object value){Rec.emit("gameSetAttribute",oid,key,oracle.Describe.value(value));attributeMap.put(key.startsWith("/save:")?key.substring(6):key,value);}
  public void removeAttribute(String key){Rec.emit("gameRemoveAttribute",oid,key);attributeMap.remove(key);}
  /** getAttributes(): only containsKey is reached (The Restless Ghost's dialogues), recorded as "gameContainsKey" and
   * answered from the stored attributes. */
  @SuppressWarnings("serial") public java.util.Map<String,Object> getAttributes(){return new java.util.HashMap<String,Object>(){@Override public boolean containsKey(Object key){Rec.emit("gameContainsKey",oid,key);return attributeMap.containsKey(key);}};}
 }
 /** Entity's `attributes` field: the GameAttributes object (the original methods below read it by that name). */
 private final GameAttributes attributes=new GameAttributes();
 public GameAttributes getGameAttributes(){return attributes;}
 /* Entity.incrementAttribute(key, amount) over the GameAttributes object, and Player.hasItem(item) (the inventory,
  * the bank, the equipment, each containsItem), inserted from the pinned source. */
 /* ORIGINAL_METHOD core/game/node/entity/Entity.java :: public void incrementAttribute(String key, int amount) { */
 /* ORIGINAL_METHOD core/game/node/entity/player/Player.java :: public boolean hasItem(Item item) { */
 /** A registered quest of the case known by its constructor values (see getQuestRepository). */
 public static final class Registered extends core.game.node.entity.player.link.quest.Quest {
  public Registered(content.data.Quests quest,int index,int button,int points,int[] configs){super(quest,index,button,points,configs);}
  @Override public core.game.node.entity.player.link.quest.Quest newInstance(Object o){return this;}
 }
}
