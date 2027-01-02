import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import org.jetbrains.org.objectweb.asm.ClassReader;
import org.jetbrains.org.objectweb.asm.ClassVisitor;
import org.jetbrains.org.objectweb.asm.ClassWriter;
import org.jetbrains.org.objectweb.asm.MethodVisitor;
import org.jetbrains.org.objectweb.asm.Opcodes;

/**
 * Build-time tool of the quests oracle (the world-trace oracle's Rewrite,
 * reduced to one kind of site). The original sources are compiled unchanged;
 * in the one class file given, every `new java.util.Random()` becomes
 * `new java.util.Random(oracle.Support.nextSeed())`, and every
 * `System.currentTimeMillis()` becomes `oracle.Support.currentTimeMillis()`
 * (TearsOfGuthix's companion), so the corpus is reproducible. Nothing else
 * is altered. Prints the number of redirected
 * sites, which the generator pins.
 *
 * Usage: Rewrite CLASS_FILE
 */
public final class Rewrite {
    static int sites;

    public static void main(String[] args) throws Exception {
        Path path = Paths.get(args[0]);
        ClassReader reader = new ClassReader(Files.readAllBytes(path));
        ClassWriter writer = new ClassWriter(reader, 0);
        reader.accept(new ClassVisitor(Opcodes.ASM9, writer) {
            @Override public MethodVisitor visitMethod(int access, String name, String descriptor, String signature, String[] exceptions) {
                MethodVisitor next = super.visitMethod(access, name, descriptor, signature, exceptions);
                return new MethodVisitor(Opcodes.ASM9, next) {
                    @Override public void visitMethodInsn(int opcode, String owner, String method, String desc, boolean isInterface) {
                        if (opcode == Opcodes.INVOKESPECIAL && owner.equals("java/util/Random") && method.equals("<init>") && desc.equals("()V")) {
                            sites++;
                            super.visitMethodInsn(Opcodes.INVOKESTATIC, "oracle/Support", "nextSeed", "()J", false);
                            super.visitMethodInsn(opcode, owner, method, "(J)V", false);
                            return;
                        }
                        if (opcode == Opcodes.INVOKESTATIC && owner.equals("java/lang/System") && method.equals("currentTimeMillis") && desc.equals("()J")) {
                            sites++;
                            super.visitMethodInsn(Opcodes.INVOKESTATIC, "oracle/Support", "currentTimeMillis", "()J", false);
                            return;
                        }
                        super.visitMethodInsn(opcode, owner, method, desc, isInterface);
                    }
                    @Override public void visitMaxs(int maxStack, int maxLocals) {
                        // The seed adds two stack slots above `new`/`dup`.
                        super.visitMaxs(maxStack + 2, maxLocals);
                    }
                };
            }
        }, 0);
        Files.write(path, writer.toByteArray());
        System.out.println(sites);
    }
}
