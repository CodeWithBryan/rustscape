// The Jungle Potion builds' RandomFunction: the quest kit's (oracle/quest-kit/stand-ins/core/tools/RandomFunction.java,
// unchanged below) plus roll(chance), the original body inserted from the pinned source (JunglePotionListeners'
// findHerb, which no case reaches).
// The quest kit's RandomFunction: the content kit's (oracle/content-kit/stand-ins/core/tools, unchanged below) plus
// getRandom(maxValue), the original body inserted from the pinned source. Its Math.random() is the nested Math below,
// which shadows java.lang.Math inside this class: "Math.random" recorded and answered from the case's "mathDraws"
// list in order (0.0 once it is used up; a new case's list starts again); abs and min are java.lang.Math's, which the
// inserted random(a, b) calls. The native side answers it with the port's own Host member (the live world: the
// world's Math.random generator).
// The content kit's text: random(a, b) and random(maxValue) inserted from the pinned source: their only outside call,
// RANDOM.nextInt(bound) (the shared generator), is recorded as "RANDOM.nextInt" and answered from the case world's
// "draws" list in order (0 once it is used up). The native side answers it with content::Services::random_next_int
// (the live world: the world's RandomFunction.RANDOM).
package core.tools;
import oracle.Rec;
public class RandomFunction {
 public static final class Generator{public int nextInt(int bound){Rec.emit("RANDOM.nextInt",bound);return oracle.Oracle.draw();}}
 public static final Generator RANDOM=new Generator();
 static final class Math{
  private static Object seen;private static int next;
  static double random(){Rec.emit("Math.random");Object raw=oracle.Oracle.worldValue("mathDraws");
   if(raw!=seen){seen=raw;next=0;}
   if(!(raw instanceof java.util.List)||next>=((java.util.List<?>)raw).size())return 0.0;
   return ((Number)((java.util.List<?>)raw).get(next++)).doubleValue();}
  static int abs(int a){return java.lang.Math.abs(a);}
  static int min(int a,int b){return java.lang.Math.min(a,b);}
 }
 /* ORIGINAL_METHOD core/tools/RandomFunction.java :: public static final int random(int a, int b) */
 /* ORIGINAL_METHOD core/tools/RandomFunction.java :: public static final int random(int maxValue) */
 /* ORIGINAL_METHOD core/tools/RandomFunction.java :: public static final int getRandom(int maxValue) { */
 /* ORIGINAL_METHOD core/tools/RandomFunction.java :: public static boolean roll(int chance) */
}
