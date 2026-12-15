package core.game.node.scenery;

import oracle.W;

/** Adapter: replace records both sceneries and answers the case's declared "replaces" (true when exhausted). */
public final class SceneryBuilder {
    public static boolean replace(Scenery remove, Scenery construct) {
        boolean ok = W.replace();
        W.emit("replace", remove.getId(), W.loc(remove.getLocation()), remove.getRotation(), construct.getId(),
            W.loc(construct.getLocation()), construct.getRotation(), ok);
        return ok;
    }
}
