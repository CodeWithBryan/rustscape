// Sir Prysin's copy of Traiborn's NPC (the weapons master's), with lock/unlock/transform recorded (below).
// Ernest the Chicken's copy of The Restless Ghost's NPC (clear recorded "npcClear", as the Mage Training Arena's
// corpus records it; a prototype made with a null location is not in the scenario's list). The Restless Ghost's is a copy of Morgan's corpus's NPC (the quest kit's, oracle/quest-kit/stand-ins, with the members
// VampireSlayerPlugin calls on the Count Draynor it makes: setRespawn (recorded "npcSetRespawn"), setAttribute (recorded
// "npcSetAttribute" with the key and the described value, unstored) and isActive (recorded "npcActive", answered from
// the case world's "npcActive", true when absent)), plus the members RestlessGhostNPC overrides or calls, compile-only
// (tick, isAttackable, finalizeDeath, isHidden, getRespawnTick, getAttribute, removeAttribute, clear: its behaviour is
// the npc-classes corpus's), and a constructor for an AbstractNPC made by content (RestlessGhostPlugin's GHOST).
// The quest kit's NPC (a content class's static NPC at the end): the content kit's (oracle/content-kit/stand-ins, unchanged below) plus NPC.create(id, location)
// (DruidicRitual's close event script; PriestInPerilUseListener's Drezel), recorded as "npcCreate" with the id and
// the location, a new NPC of the scenario's list that is never initialised, and setName/getName (recorded "npcSetName"
// and "npcName"; the name is kept, "null" when never set: the definition's name is not modelled).
// Replaces the dialogue-dsl NPC stand-in for content ports: the same members, plus openShop(player) (the Lumbridge
// shopkeepers) and the Entity calls below, recorded as "openShop" with the NPC's and the player's oids and answered from the case world's "shop"
// (absent: true). NPC.openShop's own body (the assistant's lookup of the keeper, Shops, the dialogue end) is not
// compiled here: the native side answers it with content::Services::open_shop.
package core.game.node.entity.npc;
import oracle.Rec;import core.game.node.entity.player.Player;
public class NPC extends core.game.node.entity.Entity {
 public static final class Queue{final int oid;Queue(int o){oid=o;}public void reset(){Rec.emit("walkReset",oid);}}
 public static final class Pulses{final int oid;Pulses(int o){oid=o;}public void clear(){Rec.emit("pulseClear",oid);}}
 public final int oid;public int rawId;public NPC rawShown;public Player rawDialoguePlayer;
 public NPC(int oid,int id){this.oid=oid;this.rawId=id;this.rawShown=this;}
 /** {@code new NPC(id)}: joins the scenario's NPC list. */
 public NPC(int id){this(oracle.Oracle.npcs.size(),id);oracle.Oracle.npcs.add(this);Rec.emit("newNpc",oid,id);}
 public int oid(){return oid;}
 public int getId(){Rec.emit("npcId",oid);return rawId;}
 public void setDialoguePlayer(Player p){Rec.emit("dialoguePlayer",oid,p==null?null:p.oid);rawDialoguePlayer=p;}
 public Queue getWalkingQueue(){Rec.emit("walkingQueue",oid);return new Queue(oid);}
 public Pulses getPulseManager(){Rec.emit("pulseManager",oid);return new Pulses(oid);}
 public boolean openShop(Player p){Rec.emit("openShop",oid,p==null?null:p.oid);return !Boolean.FALSE.equals(oracle.Oracle.worldValue("shop"));}
 // The Entity calls content makes on an NPC, recorded with ["npc", oid] (Entity.sendChat, animate, graphics,
 // visualize, getAnimator().forceAnimation); each answers true, as the original's masks accept an update.
 java.util.List<Object> who(){return java.util.Arrays.asList("npc",oid);}
 public boolean sendChat(String s){Rec.emit("sendChat",who(),s);return true;}
 public boolean animate(core.game.world.update.flag.context.Animation a){Rec.emit("animate",who(),a==null?null:a.rec());return true;}
 public boolean graphics(core.game.world.update.flag.context.Graphics g){Rec.emit("graphics",who(),g==null?null:g.rec());return true;}
 public boolean visualize(core.game.world.update.flag.context.Animation a,core.game.world.update.flag.context.Graphics g){Rec.emit("visualize",who(),a==null?null:a.rec(),g==null?null:g.rec());return true;}
 public core.game.node.entity.impl.Animator getAnimator(){return new core.game.node.entity.impl.Animator(who());}
 // isWalks/setWalks of a scenario NPC (HaroldDialogueFile holds Harold still while he drinks and rolls): recorded
 // "isWalks"/"setWalks", the flag kept (true at first, as a spawned NPC's definition gives Harold). A static NPC's
 // (oid -1, below) are recorded "npcWalks"/"npcSetWalks" with its flags kept per case.
 public boolean walks=true;
 public static NPC create(int id,core.game.world.map.Location location){
  Rec.emit("npcCreate",id,location==null?null:java.util.Arrays.asList(location.x,location.y,location.z));
  NPC n=new NPC(oracle.Oracle.npcs.size(),id);oracle.Oracle.npcs.add(n);return n;}
 public String rawName;
 public void setName(String name){Rec.emit("npcSetName",oid,name);rawName=name;}
 public String getName(){Rec.emit("npcName",oid);return rawName;}
 public NPC getShownNPC(Player p){Rec.emit("shownNpc",oid,p==null?null:p.oid);return rawShown;}
 // A content class's static NPC (ShamusTreeListener's SHAMUS): new NPC(id, location), made once when the class loads
 // (unrecorded, oid -1, not in the scenario's list), with init(), setWalks/isWalks, setInvisible/isInvisible,
 // getProperties (its spawn location) and getDialoguePlayer, each recorded with the oid and the id. The JVM keeps a
 // class's static state across cases: its flags are kept per case instead (as made: visible, not walking).
 public core.game.world.map.Location rawSpawn;
 public NPC(int id,core.game.world.map.Location location){this(-1,id);rawSpawn=location;}
 static java.util.List<NPC> era;static java.util.Map<NPC,boolean[]> statics;
 boolean[] flags(){if(era!=oracle.Oracle.npcs){era=oracle.Oracle.npcs;statics=new java.util.IdentityHashMap<>();}return statics.computeIfAbsent(this,k->new boolean[2]);}
 public void init(){Rec.emit("npcInit",oid,rawId);}
 public void setRespawn(boolean respawn){Rec.emit("npcSetRespawn",oid,respawn);}
 public void setAttribute(String key,Object value){Rec.emit("npcSetAttribute",oid,key,oracle.Describe.value(value));}
 public boolean isActive(){Rec.emit("npcActive",oid);return !Boolean.FALSE.equals(oracle.Oracle.worldValue("npcActive"));}
 // Sir Prysin's lock, unlock and transform (SirPyrsinDialogue's Silverlight pulse): recorded "npcLock",
 // "npcUnlock" and "npcTransform" with the oid (and the id, which getId answers from then on).
 public void lock(){Rec.emit("npcLock",oid);}
 public void unlock(){Rec.emit("npcUnlock",oid);}
 public NPC transform(int id){Rec.emit("npcTransform",oid,id);rawId=id;return this;}
 public boolean isNeverWalks(){throw new UnsupportedOperationException("NPC.isNeverWalks");}
 public void setNeverWalks(boolean neverWalks){throw new UnsupportedOperationException("NPC.setNeverWalks");}
 public void setWalks(boolean w){
  if(oid!=-1){Rec.emit("setWalks",oid,w);walks=w;return;}
  Rec.emit("npcSetWalks",oid,rawId,w);flags()[0]=w;}
 public boolean isWalks(){
  if(oid!=-1){Rec.emit("isWalks",oid);return walks;}
  Rec.emit("npcWalks",oid,rawId);return flags()[0];}
 public void setInvisible(boolean invisible){Rec.emit("npcSetInvisible",oid,rawId,invisible);flags()[1]=invisible;}
 public boolean isInvisible(){Rec.emit("npcInvisible",oid,rawId);return flags()[1];}
 public core.game.node.entity.impl.Properties getProperties(){Rec.emit("npcProperties",oid,rawId);return new core.game.node.entity.impl.Properties(oid,rawSpawn);}
 // A scenario NPC's location (HaroldDialogueFile's Blurberry graphics at Harold): recorded "npcLocation" with the oid,
 // answered from the case world's "npcAt" ([x, y, z], Harold's spawn at the Toad and Chicken when absent).
 public core.game.world.map.Location getLocation(){Rec.emit("npcLocation",oid);Object at=oracle.Oracle.worldValue("npcAt");
  if(!(at instanceof java.util.List))return new core.game.world.map.Location(2906,3537,0);java.util.List l=(java.util.List)at;
  return new core.game.world.map.Location(Rec.n(l.get(0)),Rec.n(l.get(1)),Rec.n(l.get(2)));}
 public Player getDialoguePlayer(){Rec.emit("npcDialoguePlayer",oid,rawId);return rawDialoguePlayer;}
 /** An AbstractNPC content makes (new RestlessGhostNPC(id, location)): joins the scenario's NPC list, recorded
  * "abstractNpc" with the oid, the id and the location. */
 protected NPC(int id,core.game.world.map.Location location,boolean made){this(made?oracle.Oracle.npcs.size():-1,id);if(!made)return;oracle.Oracle.npcs.add(this);
  Rec.emit("abstractNpc",oid,id,location==null?null:java.util.Arrays.asList(location.x,location.y,location.z));}
 public void tick(){throw new IllegalStateException("NPC.tick is not modelled by the kit");}
 public boolean isAttackable(core.game.node.entity.Entity entity,core.game.node.entity.combat.CombatStyle style,boolean message){throw new IllegalStateException("NPC.isAttackable is not modelled by the kit");}
 public void finalizeDeath(core.game.node.entity.Entity killer){throw new IllegalStateException("NPC.finalizeDeath is not modelled by the kit");}
 public boolean isHidden(Player player){throw new IllegalStateException("NPC.isHidden is not modelled by the kit");}
 public int getRespawnTick(){throw new IllegalStateException("NPC.getRespawnTick is not modelled by the kit");}
 public <T> T getAttribute(String key,T fail){throw new IllegalStateException("NPC.getAttribute is not modelled by the kit");}
 public void removeAttribute(String key){throw new IllegalStateException("NPC.removeAttribute is not modelled by the kit");}
 public void clear(){Rec.emit("npcClear",oid);}
}
