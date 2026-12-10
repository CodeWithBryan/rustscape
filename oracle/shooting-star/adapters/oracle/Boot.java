package oracle;

import java.io.BufferedReader;
import java.io.File;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.Field;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;

/**
 * Runs each case in a class loader of its own over the compiled classes
 * (args[0]): the original's companions (the star, the tick delay, the
 * scoreboard) and ServerStore start fresh for every case. Math.random's
 * generator is seeded per case by the case's loader.
 */
public final class Boot {
    public static void main(String[] args) throws Throwable {
        // The static final field is written through Unsafe (Random's class is initialised first).
        Field theUnsafe = sun.misc.Unsafe.class.getDeclaredField("theUnsafe");
        theUnsafe.setAccessible(true);
        sun.misc.Unsafe unsafe = (sun.misc.Unsafe) theUnsafe.get(null);
        Class.forName("kotlin.random.Random", true, Boot.class.getClassLoader());
        Field f = kotlin.random.Random.class.getDeclaredField("defaultRandom");
        unsafe.putObject(unsafe.staticFieldBase(f), unsafe.staticFieldOffset(f), new Draws());
        URL[] classes = { new File(args[0]).toURI().toURL() };
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintStream out = new PrintStream(System.out, false, "UTF-8");
        for (String line; (line = in.readLine()) != null; ) {
            if (line.isEmpty()) continue;
            try (URLClassLoader loader = new URLClassLoader(classes, Boot.class.getClassLoader())) {
                Class<?> oracle = Class.forName("oracle.Oracle", true, loader);
                out.println((String) oracle.getMethod("run", String.class).invoke(null, line));
            }
        }
        out.flush();
    }

    /** Math.random()'s generator, seeded. */
    public static void seedMath(long seed) throws Exception {
        Class<?> holder = Class.forName("java.lang.Math$RandomNumberGeneratorHolder");
        Field f = holder.getDeclaredField("randomNumberGenerator");
        f.setAccessible(true);
        ((java.util.Random) f.get(null)).setSeed(seed);
    }
}
