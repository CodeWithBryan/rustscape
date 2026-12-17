package core.game.node.entity.player.link.appearance;
/** Adapter: rideCart recorded (the animations and the appearance sync are the appearance port's). */
public final class Appearance {
    public void rideCart(boolean ride) { oracle.W.emit("rideCart", ride); }
}
