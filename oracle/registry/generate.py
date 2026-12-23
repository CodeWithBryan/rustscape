"""Run the pinned AccountRegister.read (opcodes 147, 186, 36) on JDK 11 and record its replies.

The complete original AccountRegister and RegistryResponse classes, UserAccountInfo,
ByteBufferUtils, Constants and the original Login.decryptRSABuffer method run unchanged.
Adapters (oracle/registry/adapters): IoSession records queued replies; GameWorld's
authenticator records canCreateAccountWith/createAccountWith calls and answers from a set of
taken names; its pulser keeps submitted pulses, which the harness runs after the read; the
logger is silent. Java/Kotlin are test oracles only. --check never updates fixtures.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = pathlib.Path(__file__).resolve().parent
RUN = ROOT / "runs/registry-oracle"
SERVER = ROOT / "reference/server/Server/src/main"
FIXTURE = ROOT / "fixtures/registry"

spec = importlib.util.spec_from_file_location("login_generate", ROOT / "oracle/login/generate.py")
login = importlib.util.module_from_spec(spec)
spec.loader.exec_module(login)


def generate(check):
    read, run, write_text = login.read, login.run, None
    lock = json.loads(read(ROOT / "upstream.lock.json"))
    path = ROOT / "reference/server"
    if run(["git", "-C", path, "rev-parse", "HEAD"]).stdout.decode().strip() != lock["server"]["commit"]:
        raise RuntimeError("server reference differs from pin")
    run(["git", "-C", path, "diff", "--quiet", "HEAD", "--"])
    jars = login.artifacts()
    RUN.mkdir(parents=True, exist_ok=True)
    generated, classes = RUN / "generated", RUN / "classes"
    for folder in [generated, classes]:
        folder.mkdir(exist_ok=True)

    def write(name, text):
        target = generated / name
        target.write_text(text, encoding="utf-8", newline="\n")
        return target

    constants = read(SERVER / "core/ServerConstants.kt")
    exp = re.search(r'var EXPONENT = BigInteger\("([0-9]+)"\)', constants).group(1)
    mod = re.search(r'var MODULUS = BigInteger\("([0-9]+)"\)', constants).group(1)
    login_source = read(SERVER / "core/net/packet/in/Login.kt")
    decrypt = login.method(login_source, "@JvmStatic fun decryptRSABuffer(")
    kotlin_inputs = [
        write("Login.kt", "package core.net.packet.`in`\nimport java.math.BigInteger\nimport java.nio.ByteBuffer\n"
              "import java.nio.BufferUnderflowException\nobject Login {\n" + decrypt + "\n}\n"),
        write("ServerConstants.kt", "package core\nimport java.math.BigInteger\nclass ServerConstants { companion object {"
              f'\n@JvmField var EXPONENT = BigInteger("{exp}")\n@JvmField var MODULUS = BigInteger("{mod}")\n}} }}\n'),
        write("Log.kt", read(ROOT / "oracle/login/Log.kt")),
        write("ContentAPI.kt", read(HERE / "adapters/ContentAPI.kt")),
    ]
    for name in ["core/auth/UserAccountInfo.kt", "core/cache/misc/buffer/ByteBufferUtils.kt"]:
        read(SERVER / name)
        kotlin_inputs.append(SERVER / name)
    stdlib = next(jar for jar in jars if jar.name.startswith("kotlin-stdlib-"))
    library_cp = os.pathsep.join(map(str, [classes, stdlib]))
    compiler = ["java", "-cp", os.pathsep.join(map(str, jars)), "org.jetbrains.kotlin.cli.jvm.K2JVMCompiler",
                "-no-stdlib", "-no-reflect", "-jvm-target", "11", "-classpath", library_cp, "-d", classes]
    run([*compiler, *kotlin_inputs])
    java_inputs = [HERE / "adapters" / name for name in ["IoSession.java", "Pulse.java", "SystemLogger.java", "Authenticator.java", "Pulser.java", "GameWorld.java"]]
    java_inputs += [SERVER / name for name in ["core/net/Constants.java", "core/net/registry/AccountRegister.java",
                                                 "core/net/registry/RegistryResponse.java"]]
    for source in java_inputs:
        read(source)
    run(["javac", "--release", "11", "-encoding", "UTF-8", "-cp", library_cp, "-d", classes, *java_inputs])
    harness = HERE / "RegistryOracle.kt"
    read(harness)
    read(pathlib.Path(__file__))
    run([*compiler, harness])
    data = run(["java", "-Djava.awt.headless=true", "-cp", library_cp, "RegistryOracleKt"]).stdout.replace(b"\r", b"")
    cases = [json.loads(line) for line in data.splitlines() if line]
    provenance = {"format": 1, "upstream": lock["server"], "sources": dict(sorted(login.SOURCES.items())),
        "caseCount": len(cases), "fixtureSha256": hashlib.sha256(data).hexdigest(),
        "sourceHashAlgorithm": "sha256, CR removed", "kotlinCompiler": "1.8.20",
        "scope": "Complete original AccountRegister.read and RegistryResponse, UserAccountInfo, ByteBufferUtils, Constants "
                 "and Login.decryptRSABuffer. Adapters: reply recording session, recording authenticator over a taken-name "
                 "set, pulser run after the read, silent logger. No socket framing, storage backend or password hashing."}
    if check:
        if (FIXTURE / "oracle.jsonl").read_bytes().replace(b"\r", b"") != data or \
                json.loads((FIXTURE / "provenance.json").read_bytes()) != provenance:
            raise RuntimeError("Registry oracle output/provenance differs; inspect before regeneration")
        print(f"{len(cases)} original AccountRegister cases reproduced.")
    else:
        FIXTURE.mkdir(parents=True, exist_ok=True)
        (FIXTURE / "oracle.jsonl").write_bytes(data)
        (FIXTURE / "provenance.json").write_bytes((json.dumps(provenance, indent=2, sort_keys=True) + "\n").encode())
        print(f"Generated {len(cases)} original AccountRegister cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--java-home", type=pathlib.Path, help="JDK 11 home for the Kotlin 1.8.20 compiler")
    args = parser.parse_args()
    home = args.java_home or (pathlib.Path(os.environ["RS09_ORACLE_JAVA_HOME"]) if "RS09_ORACLE_JAVA_HOME" in os.environ else None)
    login.JAVA_HOME = home
    generate(args.check)
