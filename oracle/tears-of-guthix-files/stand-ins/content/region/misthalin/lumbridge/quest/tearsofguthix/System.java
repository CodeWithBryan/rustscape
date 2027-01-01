// The clock of Tears of Guthix (TearsOfGuthix.daysLeft): Java and Kotlin resolve `System` to this class of the
// quest's own package before java.lang, so the unchanged sources' System.currentTimeMillis() is recorded as "now" and
// answered from the case's "now" (1700000000000 when absent). The streams forward to java.lang.System's. A file no
// other build has (oracle/tears-of-guthix-files; the quests corpus redirects the same call in its class rewrite).
package content.region.misthalin.lumbridge.quest.tearsofguthix;
public final class System {
 public static final java.io.PrintStream out=java.lang.System.out,err=java.lang.System.err;
 public static long currentTimeMillis(){oracle.Rec.emit("now");Object v=oracle.Oracle.worldValue("now");return v==null?1700000000000L:((Number)v).longValue();}
}
