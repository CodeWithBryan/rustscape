// Shell of Entity: the recording Skills and dispatch (recorded with the event's class and the altar's id).
package core.game.node.entity;
public abstract class Entity extends core.game.node.Node {
 private final core.game.node.entity.skill.Skills skills=new core.game.node.entity.skill.Skills();
 public core.game.node.entity.skill.Skills getSkills(){return skills;}
 public void dispatch(core.game.event.Event event){
  if(event instanceof core.game.event.PrayerPointsRechargeEvent)oracle.W.emit("dispatch","PrayerPointsRechargeEvent",((core.game.event.PrayerPointsRechargeEvent)event).getAltar().getId());
  else oracle.W.emit("dispatch",event.getClass().getSimpleName());}
}
