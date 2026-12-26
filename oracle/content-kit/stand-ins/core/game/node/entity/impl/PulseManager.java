// The content kit's PulseManager (a player's, GertrudesCatDialogue): run(pulse) recorded "pulseRun" with the player's
// oid and the pulse's delay, and the pulse kept for the case's pulse action (oracle/content-kit/ops/pulse.java, through
// the quest kit's core.game.world.KitPulses: looked up by name, since only the overlay's GameWorld declares it), which
// runs one pulse() as the Pulser would; the clearing of the player's other pulses and the type are not modelled.
package core.game.node.entity.impl;
import oracle.Rec;
public class PulseManager {
 final int oid;public PulseManager(int oid){this.oid=oid;}
 public void run(core.game.system.task.Pulse pulse){Rec.emit("pulseRun",oid,pulse.getDelay());
  try{Class.forName("core.game.world.KitPulses").getMethod("keep",core.game.system.task.Pulse.class).invoke(null,pulse);}
  catch(ReflectiveOperationException e){throw new IllegalStateException("KitPulses: "+e);}}
}
