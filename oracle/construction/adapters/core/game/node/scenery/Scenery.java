package core.game.node.scenery;

/** Adapter: the scenery members construction names; this corpus has no scenery. */
public class Scenery extends core.game.node.Node {
    public int getId() { throw oracle.W.unreached("Scenery.getId"); }
    public int getType() { throw oracle.W.unreached("Scenery.getType"); }
    public int getRotation() { throw oracle.W.unreached("Scenery.getRotation"); }
    public int getSizeX() { throw oracle.W.unreached("Scenery.getSizeX"); }
    public int getSizeY() { throw oracle.W.unreached("Scenery.getSizeY"); }
    public Scenery transform(int id) { throw oracle.W.unreached("Scenery.transform"); }
    public Scenery transform(int id, int rotation) { throw oracle.W.unreached("Scenery.transform"); }
    public Scenery transform(int id, int rotation, int type) { throw oracle.W.unreached("Scenery.transform"); }
    public Scenery transform(int id, int rotation, core.game.world.map.Location l) { throw oracle.W.unreached("Scenery.transform"); }
}
