package core.game.container.impl;
import oracle.W;
/** Adapter: open recorded (the bank interface is the bank port's). */
public final class BankContainer {
    public void open() { W.emit("bankOpen"); }
}
