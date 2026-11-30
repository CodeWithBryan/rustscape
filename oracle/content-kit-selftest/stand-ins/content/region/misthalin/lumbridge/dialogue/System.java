// The kit self-test's overlay (oracle/content-kit-selftest): a copy of the kit's System stand-in, so the corpus shows an
// overlay file replacing a kit stand-in of the same path and hashed into this corpus's provenance instead.
// The clock of the Lumbridge dialogues: Java resolves `System` to this class of the dialogues' own package before
// java.lang, so the unchanged sources' System.currentTimeMillis() is recorded as "now" and answered from the case's
// "now" (1700000000000 when absent). The streams forward to java.lang.System's.
package content.region.misthalin.lumbridge.dialogue;
public final class System {
 public static final java.io.PrintStream out=java.lang.System.out,err=java.lang.System.err;
 public static long currentTimeMillis(){oracle.Rec.emit("now");Object v=oracle.Oracle.worldValue("now");return v==null?1700000000000L:((Number)v).longValue();}
}
