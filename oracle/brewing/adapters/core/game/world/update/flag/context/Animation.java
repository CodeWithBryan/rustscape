// Shell of Animation: its id and the duration the case declares ("durations", 1 when absent, as a missing definition).
package core.game.world.update.flag.context;
public class Animation {
 private final int id;public Animation(int id){this.id=id;}
 public int getId(){return id;}
 public int getDuration(){return oracle.W.duration(id);}
}
