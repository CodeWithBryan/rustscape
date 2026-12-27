// The clock of the classes of content.region.misthalin.varrock.quest.gertrude: Java and Kotlin resolve `System` to this class of the package before java.lang,
// so the unchanged sources' System.currentTimeMillis() is recorded as "millis" and answered from the case's "now".
package content.region.misthalin.varrock.quest.gertrude;
public final class System {
    public static long currentTimeMillis() { oracle.W.emit("millis"); return oracle.W.now(); }
}
