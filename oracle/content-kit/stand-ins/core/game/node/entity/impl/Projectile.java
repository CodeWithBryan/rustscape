// Recording stand-in for Projectile.create(source, victim, id, startHeight, endHeight, startDelay, speed, angle,
// distance), recorded "projectileCreate" with the source's oid (an NPC's; "Player" for a player), the victim's (null
// when there is none) and the seven values (ProfessorOddensteinPlugin). The original only builds the projectile (its
// source's centre location read); nothing more is modelled: a projectile sent is not.
package core.game.node.entity.impl;
import oracle.Rec;
public class Projectile {
 private static Object oid(core.game.node.entity.Entity e){return e instanceof core.game.node.entity.npc.NPC?((core.game.node.entity.npc.NPC)e).oid:(e==null?null:"Player");}
 public static Projectile create(core.game.node.entity.Entity source,core.game.node.entity.Entity victim,int projectileId,int startHeight,int endHeight,int startDelay,int speed,int angle,int distance){
  Rec.emit("projectileCreate",oid(source),oid(victim),projectileId,startHeight,endHeight,startDelay,speed,angle,distance);return new Projectile();}
}
