// BlastFurnaceForemanDialogue's overlay of the kit's Pulse stand-in (oracle/content-kit/stand-ins): the kit's, plus the
// original's no-argument constructor (`Pulse() { this(1); }`), which the foreman's flashing pulses use.
// Recording stand-in for Pulse: the constructors content calls and the abstract pulse(). A pulse submitted to
// GameWorld.Pulser (the quest kit's GameWorld) is recorded with its delay and never run: what it does a tick later is
// not part of the action that submitted it.
package core.game.system.task;
public abstract class Pulse {
 private final int delay;
 public Pulse(){this(1);}
 public Pulse(int delay){this.delay=delay;}
 public Pulse(int delay,core.game.node.Node... checks){this.delay=delay;}
 public int getDelay(){return delay;}
 public abstract boolean pulse();
}
