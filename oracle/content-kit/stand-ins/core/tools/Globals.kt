// Stand-in for core/tools/Globals.kt's colorize: imported by SirPyrsinDialogue (a static import of
// core.tools.GlobalsKt.colorize) but never called there. Compile-only: it fails if a case reaches it.
package core.tools

fun colorize(line: String): String = throw IllegalStateException("colorize is not modelled by the kit: $line")
