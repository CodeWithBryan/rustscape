import core.ServerConstants
import core.game.world.GameWorld
import core.net.IoSession
import core.net.registry.AccountRegister
import java.io.ByteArrayOutputStream
import java.math.BigInteger
import java.nio.ByteBuffer

// Runs the pinned AccountRegister.read over the bytes after each opcode, as
// HSReadEvent passes them, and records the queued replies, the
// authenticator calls and any exception the read throws.

private fun hex(bytes: ByteArray): String = bytes.joinToString("") { "%02x".format(it.toInt() and 255) }
private fun str(value: String): String = "\"" + value.map { c -> when (c) {
    '\\' -> "\\\\"; '"' -> "\\\""; else -> if (c.code < 32 || c.code > 126) "\\u%04x".format(c.code) else c.toString()
} }.joinToString("") + "\""

private val PUBLIC = BigInteger("65537")

private fun cstr(text: String, terminated: Boolean = true): ByteArray =
    text.toByteArray(Charsets.ISO_8859_1) + if (terminated) byteArrayOf(0) else byteArrayOf()

/** CreateManager.createAccount's block, with every field explicit. */
private fun block(
    name: String, password: String, header: Int = 10, revision: Int = 530,
    day: Int = 3, month: Int = 4, year: Int = 1990, country: Int = 1, affiliate: Int = 0,
    nameTerminated: Boolean = true,
): ByteArray {
    val out = ByteArrayOutputStream()
    fun p1(v: Int) = out.write(v and 255)
    fun p2(v: Int) { p1(v shr 8); p1(v) }
    fun p4(v: Int) { p2(v shr 16); p2(v) }
    p1(header); p2(12345); p2(revision)
    out.write(cstr(name, nameTerminated)); p4(0x1234567)
    out.write(cstr(password)); p4(0x7654321)
    p2(affiliate); p1(day); p1(month); p4(42); p2(year); p2(country); p4(99)
    return out.toByteArray()
}

/** The opcode-36 buffer after the opcode: the outer size, then the RSA frame. */
private fun create(block: ByteArray, truncate: Int? = null, outerSize: Int? = null): ByteArray {
    val plain = if (truncate == null) block else block.copyOf(truncate)
    val encrypted = BigInteger(plain).modPow(PUBLIC, ServerConstants.MODULUS).toByteArray()
    val frame = byteArrayOf(encrypted.size.toByte()) + encrypted
    return byteArrayOf((outerSize ?: frame.size).toByte()) + frame
}

private var count = 0
private fun case(id: String, opcode: Int, buffer: ByteArray, taken: List<String> = listOf("alice", "zezima")) {
    val session = IoSession()
    GameWorld.authenticator = core.game.world.Authenticator().also { it.taken.addAll(taken) }
    GameWorld.pulser = core.game.world.Pulser()
    var exception: String? = null
    try {
        AccountRegister.read(session, opcode, ByteBuffer.wrap(buffer))
    } catch (e: Exception) {
        exception = e.javaClass.simpleName
    }
    val deferred = GameWorld.pulser.submitted.size
    for (pulse in GameWorld.pulser.submitted) pulse.pulse()
    val auth = GameWorld.authenticator
    println("{" + listOf(
        "\"id\":" + str(id),
        "\"opcode\":$opcode",
        "\"buffer\":" + str(hex(buffer)),
        "\"taken\":[" + taken.joinToString(",") { str(it) } + "]",
        "\"replies\":[" + session.queued.joinToString(",") { str(hex(it)) } + "]",
        "\"deferred\":$deferred",
        "\"checked\":[" + auth.checked.joinToString(",") { str(it) } + "]",
        "\"created\":[" + auth.created.joinToString(",") { "[" + str(it[0]) + "," + str(it[1]) + "]" } + "]",
        "\"exception\":" + (exception?.let { str(it) } ?: "null"),
    ).joinToString(",") + "}")
    count++
}

fun main() {
    // 147: day, month, year, country. The values are read and not checked.
    case("details", 147, byteArrayOf(3, 4, 0x07, 0xc6.toByte(), 0, 1))
    case("details_extremes", 147, byteArrayOf(-1, -1, -1, -1, -1, -1))
    case("details_zero", 147, ByteArray(6))
    for (size in 0 until 6) case("details_short_$size", 147, ByteArray(size) { 1 })

    // 186: the name check.
    val names = listOf(
        "bob", "Bob", "New Guy", "new_guy", "a", "abcdefghijkl", "abcdefghijklm", "",
        "a|b", "|", "||||||||||||||", "Alice", "ALICE", "zezima", "bad-name", "dot.name",
        "tab\tname", "12345", "_", "__________12", " leading", "trailing ", "a b c d e f",
        "\u00c0bc", "caf\u00e9", "\u00ff", "x".repeat(40),
    )
    for (name in names) case("name_${hex(cstr(name, false))}", 186, cstr(name))
    case("name_unterminated", 186, cstr("bob", false))
    case("name_empty_buffer", 186, byteArrayOf())
    case("name_high_bytes", 186, byteArrayOf(0x80.toByte(), 0xfe.toByte(), 0))
    case("name_free_when_nothing_taken", 186, cstr("Alice"), listOf())

    // 36: create, in AccountRegister's check order.
    val good = block("New Guy", "secret1")
    case("create", 36, create(good))
    case("create_taken", 36, create(block("Alice", "secret1")))
    case("create_free_when_nothing_taken", 36, create(block("Alice", "secret1")), listOf())
    for (header in listOf(0, 9, 11, 0x80, 0xff)) case("create_header_$header", 36, create(block("bob", "secret1", header = header)))
    for (revision in listOf(0, 529, 531, 0xffff, 530 + 65536)) case("create_revision_$revision", 36, create(block("bob", "secret1", revision = revision)))
    for (length in listOf(0, 1, 4, 5, 6, 19, 20, 21, 40)) case("create_password_$length", 36, create(block("bob", "p".repeat(length))))
    case("create_password_is_name", 36, create(block("bob12", "bob12")))
    case("create_password_is_normalized_name", 36, create(block("Bob Two", "bob_two")))
    case("create_password_is_name_other_case", 36, create(block("bobby", "Bobby")))
    case("create_short_password_and_bad_name", 36, create(block("bad-name", "abc")))
    case("create_password_is_bad_name", 36, create(block("bad|-x", "bad-x")))
    for (name in listOf("bad-name", "", "abcdefghijklm", "a|b", "\u00c0bc", "x".repeat(30), "Zezima", "A B")) {
        case("create_name_${hex(cstr(name, false))}", 36, create(block(name, "secret1")))
    }
    case("create_high_password", 36, create(block("bob", "p\u00e9\u00ffsswd")))
    case("create_dates", 36, create(block("bob", "secret1", day = 0xff, month = 0x80, year = 0xffff, country = 0xffff, affiliate = 0xffff)))
    // Ends early: the header and revision checks, the password checks and the tail.
    for (size in listOf(1, 2, 3, 4, 5, 8, 9, 12, 13, 17, good.size - 1, good.size - 4, good.size - 9))
        case("create_truncated_$size", 36, create(good, truncate = size))
    case("create_short_password_then_truncated", 36, create(block("bob", "abc"), truncate = 16))
    case("create_unterminated_name", 36, create(block("bob", "secret1", nameTerminated = false), truncate = 8))
    // The RSA frame itself: empty, cut short, a length past the bytes.
    case("create_empty", 36, byteArrayOf())
    case("create_size_only", 36, byteArrayOf(1))
    case("create_zero_frame", 36, byteArrayOf(1, 0))
    val whole = create(good)
    case("create_frame_cut", 36, whole.copyOf(whole.size - 10).also { it[0] = (it.size - 1).toByte() })
    System.err.println("$count registry cases")
}
