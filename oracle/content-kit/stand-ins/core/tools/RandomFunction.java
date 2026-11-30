// Stand-in for RandomFunction with the original random(a, b) and random(maxValue) inserted from the pinned source:
// their only outside call, RANDOM.nextInt(bound) (the shared generator), is recorded as "RANDOM.nextInt" and answered
// from the case world's "draws" list in order (0 once it is used up). The native side answers it with
// content::Services::random_next_int (the live world: the world's RandomFunction.RANDOM).
package core.tools;
import oracle.Rec;
public class RandomFunction {
 public static final class Generator{public int nextInt(int bound){Rec.emit("RANDOM.nextInt",bound);return oracle.Oracle.draw();}}
 public static final Generator RANDOM=new Generator();
 /* ORIGINAL_METHOD core/tools/RandomFunction.java :: public static final int random(int a, int b) */
 /* ORIGINAL_METHOD core/tools/RandomFunction.java :: public static final int random(int maxValue) */
}
