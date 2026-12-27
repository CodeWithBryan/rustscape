// The clock of the classes of content.global.handlers.item.withnpc: Java and Kotlin resolve `System` to this class of the package before java.lang,
// so the unchanged sources' System.currentTimeMillis() is recorded as "millis" and answered from the case's "now".
package content.global.handlers.item.withnpc;
public final class System {
    public static long currentTimeMillis() { oracle.W.emit("millis"); return oracle.W.now(); }
}
