import java.io.ByteArrayInputStream
import java.io.DataInputStream
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.Paths
import java.util.TreeMap
import java.util.TreeSet
import java.util.jar.JarFile

/**
 * Inspects a pinned detekt-cli all-jar by reading JVM `.class` metadata and bytecode directly
 * (works identically on shaded 1.x jars and unshaded 2.x jars without loading unrelated IDE classes)
 * and emits:
 *   - `<out>/<ver>/kt-hierarchy.json` & `.txt` (KtElement class/interface hierarchy + accept dispatch)
 *   - `<out>/<ver>/visitor-chain.json` & `.txt` (KtVisitor / KtVisitorVoid / KtTreeVisitorVoid / DetektVisitor / Rule chains)
 *   - `<out>/<ver>/psi-utils.txt` (public methods on KtPsiUtil and org.jetbrains.kotlin.psi.psiUtil.*)
 *   - `<out>/<ver>/element-types.txt` (every `IElementType` constant of KtTokens, KtNodeTypes,
 *     KtStubElementTypes, KDocTokens, KDocElementTypes and TokenType, and every `TokenSet`
 *     constant, read by loading the holders from the jar: their static initialisers run)
 *
 * Usage:
 *   GenTables <detekt-cli-all.jar> <version-label> <output-dir>
 */
object GenTables {
    private const val ACC_PUBLIC = 0x0001
    private const val ACC_STATIC = 0x0008
    private const val ACC_INTERFACE = 0x0200
    private const val ACC_ABSTRACT = 0x0400
    private const val ACC_SYNTHETIC = 0x1000

    data class InvokeTarget(val opcode: String, val owner: String, val name: String, val desc: String)

    data class MethodInfo(
        val access: Int,
        val name: String,
        val desc: String,
        val invokes: List<InvokeTarget>,
    )

    data class ClassInfo(
        val internalName: String,
        val access: Int,
        val superName: String?,
        val interfaces: List<String>,
        val methods: List<MethodInfo>,
    ) {
        val fqn: String get() = internalName.replace('/', '.')
        val simpleName: String get() = internalName.substringAfterLast('/')
        val kind: String
            get() = when {
                (access and ACC_INTERFACE) != 0 -> "interface"
                (access and ACC_ABSTRACT) != 0 -> "abstract"
                else -> "class"
            }
    }

    @JvmStatic
    fun main(args: Array<String>) {
        if (args.size != 3) {
            System.err.println("usage: GenTables <detekt-cli-all.jar> <version-label> <output-dir>")
            kotlin.system.exitProcess(2)
        }
        val jarPath = Paths.get(args[0])
        val version = args[1]
        val outDir = Paths.get(args[2]).resolve(version)
        Files.createDirectories(outDir)

        val allClasses = TreeMap<String, ClassInfo>()
        JarFile(jarPath.toFile()).use { jar ->
            val entries = jar.entries()
            while (entries.hasMoreElements()) {
                val entry = entries.nextElement()
                val name = entry.name
                if (!name.endsWith(".class")) continue
                val keep = name.startsWith("org/jetbrains/kotlin/psi/") ||
                    name.startsWith("org/jetbrains/kotlin/kdoc/psi/") ||
                    name.startsWith("com/intellij/psi/") ||
                    name.startsWith("org/jetbrains/kotlin/com/intellij/psi/") ||
                    name.startsWith("dev/detekt/api/") ||
                    name.startsWith("io/gitlab/arturbosch/detekt/api/")
                if (!keep) continue
                jar.getInputStream(entry).use { stream ->
                    val bytes = stream.readBytes()
                    val info = parseClass(bytes)
                    allClasses[normalizeInternal(info.internalName)] = normalizeClass(info)
                }
            }
        }

        emitHierarchy(allClasses, version, outDir)
        emitVisitorChains(allClasses, version, outDir)
        emitPsiUtils(allClasses, version, outDir)
        emitElementTypes(jarPath, outDir)
        System.err.println("GenTables: wrote tables for $version into $outDir")
    }

    private fun normalizeInternal(name: String): String =
        name.removePrefix("org/jetbrains/kotlin/").let { rest ->
            if (rest.startsWith("com/intellij/")) rest else name
        }

    private fun normalizeDesc(desc: String): String =
        desc.replace("Lorg/jetbrains/kotlin/com/intellij/", "Lcom/intellij/")

    private fun normalizeClass(c: ClassInfo): ClassInfo = ClassInfo(
        internalName = normalizeInternal(c.internalName),
        access = c.access,
        superName = c.superName?.let { normalizeInternal(it) },
        interfaces = c.interfaces.map { normalizeInternal(it) },
        methods = c.methods.map { m ->
            MethodInfo(
                access = m.access,
                name = m.name,
                desc = normalizeDesc(m.desc),
                invokes = m.invokes.map { inv ->
                    InvokeTarget(inv.opcode, normalizeInternal(inv.owner), inv.name, normalizeDesc(inv.desc))
                },
            )
        },
    )

    private fun emitHierarchy(classes: Map<String, ClassInfo>, version: String, outDir: Path) {
        val ancestorCache = HashMap<String, Set<String>>()
        fun ancestorsOf(internal: String): Set<String> {
            ancestorCache[internal]?.let { return it }
            val result = LinkedHashSet<String>()
            val info = classes[internal] ?: return emptySet()
            // Guard against any cyclic edge
            ancestorCache[internal] = result
            info.superName?.let { sup ->
                result.add(sup)
                result.addAll(ancestorsOf(sup))
            }
            for (iface in info.interfaces) {
                result.add(iface)
                result.addAll(ancestorsOf(iface))
            }
            return result
        }

        val ktElementInternal = "org/jetbrains/kotlin/psi/KtElement"
        val ktClasses = classes.values
            .filter { c ->
                val inScopePkg = c.internalName.startsWith("org/jetbrains/kotlin/psi/") ||
                    c.internalName.startsWith("org/jetbrains/kotlin/kdoc/psi/")
                val notNested = !c.simpleName.contains('$')
                val isKtElement = c.internalName == ktElementInternal ||
                    ktElementInternal in ancestorsOf(c.internalName)
                inScopePkg && notNested && isKtElement
            }
            .sortedBy { it.fqn }

        // Resolve accept(KtVisitor, Object) dispatch for each class (inheriting from superclass if not overridden).
        fun ownAcceptVisit(c: ClassInfo): String? {
            val acceptMethod = c.methods.firstOrNull { m ->
                m.name == "accept" &&
                    m.desc == "(Lorg/jetbrains/kotlin/psi/KtVisitor;Ljava/lang/Object;)Ljava/lang/Object;"
            } ?: return null
            return acceptMethod.invokes
                .firstOrNull { it.owner == "org/jetbrains/kotlin/psi/KtVisitor" && it.name.startsWith("visit") }
                ?.name
        }

        fun effectiveAcceptVisit(internal: String): String? {
            var cur: String? = internal
            val seen = HashSet<String>()
            while (cur != null && seen.add(cur)) {
                val c = classes[cur] ?: break
                ownAcceptVisit(c)?.let { return it }
                cur = c.superName
            }
            return null
        }

        val json = StringBuilder()
        json.append("{\n")
        json.append("  \"version\": ").append(jsonStr(version)).append(",\n")
        json.append("  \"count\": ").append(ktClasses.size).append(",\n")
        json.append("  \"classes\": [\n")

        val txt = StringBuilder()
        txt.append("# KtElement hierarchy for detekt ").append(version)
            .append(" (").append(ktClasses.size).append(" classes/interfaces)\n")
        txt.append("# Format: <SimpleName> [<kind>] accept=<visitX|-> : <supertypes...>\n")

        for ((idx, c) in ktClasses.withIndex()) {
            val anc = ancestorsOf(c.internalName)
                .filter {
                    it.startsWith("org/jetbrains/kotlin/psi/") ||
                        it.startsWith("org/jetbrains/kotlin/kdoc/psi/") ||
                        it == "com/intellij/psi/PsiElement" ||
                        it == "com/intellij/psi/PsiNameIdentifierOwner" ||
                        it == "com/intellij/psi/PsiNamedElement" ||
                        it == "com/intellij/psi/NavigatablePsiElement" ||
                        it == "com/intellij/psi/PsiFile"
                }
                .map { it.substringAfterLast('/') }
                .toCollection(TreeSet())

            val acceptVisit = effectiveAcceptVisit(c.internalName)

            json.append("    {\n")
            json.append("      \"simpleName\": ").append(jsonStr(c.simpleName)).append(",\n")
            json.append("      \"fqn\": ").append(jsonStr(c.fqn)).append(",\n")
            json.append("      \"kind\": ").append(jsonStr(c.kind)).append(",\n")
            json.append("      \"superclass\": ").append(c.superName?.replace('/', '.')?.let { jsonStr(it) } ?: "null").append(",\n")
            json.append("      \"interfaces\": [")
                .append(c.interfaces.map { it.replace('/', '.') }.sorted().joinToString(", ") { jsonStr(it) })
                .append("],\n")
            json.append("      \"ancestors\": [")
                .append(anc.joinToString(", ") { jsonStr(it) })
                .append("],\n")
            json.append("      \"acceptDispatch\": ").append(acceptVisit?.let { jsonStr(it) } ?: "null").append("\n")
            json.append("    }").append(if (idx + 1 < ktClasses.size) "," else "").append('\n')

            txt.append(c.simpleName)
                .append(" [").append(c.kind).append("]")
                .append(" accept=").append(acceptVisit ?: "-")
                .append(" : ").append(anc.joinToString(", "))
                .append('\n')
        }
        json.append("  ]\n}\n")

        Files.write(outDir.resolve("kt-hierarchy.json"), json.toString().toByteArray(StandardCharsets.UTF_8))
        Files.write(outDir.resolve("kt-hierarchy.txt"), txt.toString().toByteArray(StandardCharsets.UTF_8))
    }

    private fun emitVisitorChains(classes: Map<String, ClassInfo>, version: String, outDir: Path) {
        val ktVisitor = classes["org/jetbrains/kotlin/psi/KtVisitor"]
            ?: error("KtVisitor not found in jar for $version")

        data class VisitEntry(
            val method: String,
            val paramFqn: String,
            val paramSimple: String,
            val delegatesTo: List<String>,
        )

        val entries = TreeMap<String, VisitEntry>()
        for (m in ktVisitor.methods) {
            if (!m.name.startsWith("visit")) continue
            val paramInternal = firstParamClassInternal(m.desc) ?: continue
            val delegates = m.invokes
                .filter {
                    (it.owner == "org/jetbrains/kotlin/psi/KtVisitor" ||
                        it.owner == "com/intellij/psi/PsiElementVisitor") &&
                        it.name.startsWith("visit")
                }
                .map { it.name }
                .distinct()
            entries[m.name] = VisitEntry(
                method = m.name,
                paramFqn = paramInternal.replace('/', '.'),
                paramSimple = paramInternal.substringAfterLast('/'),
                delegatesTo = delegates,
            )
        }

        fun chainOf(method: String): List<String> {
            val chain = mutableListOf<String>()
            var cur: String? = method
            val seen = HashSet<String>()
            while (cur != null && seen.add(cur)) {
                chain.add(cur)
                cur = entries[cur]?.delegatesTo?.firstOrNull()
            }
            return chain
        }

        val extraVisitorNames = listOf(
            "org/jetbrains/kotlin/psi/KtVisitorVoid",
            "org/jetbrains/kotlin/psi/KtTreeVisitor",
            "org/jetbrains/kotlin/psi/KtTreeVisitorVoid",
            "dev/detekt/api/DetektVisitor",
            "io/gitlab/arturbosch/detekt/api/DetektVisitor",
            "dev/detekt/api/Rule",
            "io/gitlab/arturbosch/detekt/api/Rule",
        )

        val json = StringBuilder()
        json.append("{\n")
        json.append("  \"version\": ").append(jsonStr(version)).append(",\n")
        json.append("  \"ktVisitorMethods\": [\n")

        val txt = StringBuilder()
        txt.append("# KtVisitor delegation chains for detekt ").append(version)
            .append(" (").append(entries.size).append(" visit* methods)\n")

        val entryList = entries.values.toList()
        for ((idx, e) in entryList.withIndex()) {
            val chain = chainOf(e.method)
            json.append("    {\n")
            json.append("      \"method\": ").append(jsonStr(e.method)).append(",\n")
            json.append("      \"paramSimple\": ").append(jsonStr(e.paramSimple)).append(",\n")
            json.append("      \"paramFqn\": ").append(jsonStr(e.paramFqn)).append(",\n")
            json.append("      \"delegatesTo\": [").append(e.delegatesTo.joinToString(", ") { jsonStr(it) }).append("],\n")
            json.append("      \"chain\": [").append(chain.joinToString(", ") { jsonStr(it) }).append("]\n")
            json.append("    }").append(if (idx + 1 < entryList.size) "," else "").append('\n')

            txt.append(e.method).append('(').append(e.paramSimple).append(") -> ")
                .append(chain.joinToString(" -> "))
                .append('\n')
        }
        json.append("  ],\n")

        json.append("  \"visitorSubclasses\": {\n")
        txt.append("\n# Visitor subclasses & Rule visit hooks\n")
        val presentExtras = extraVisitorNames.mapNotNull { classes[it] }
        for ((cIdx, c) in presentExtras.withIndex()) {
            val visitMethods = c.methods
                .filter {
                    (it.access and ACC_SYNTHETIC) == 0 &&
                        (it.name.startsWith("visit") || it.name == "preVisit" || it.name == "postVisit")
                }
                .sortedWith(compareBy({ it.name }, { it.desc }))

            json.append("    ").append(jsonStr(c.fqn)).append(": {\n")
            json.append("      \"superclass\": ").append(c.superName?.replace('/', '.')?.let { jsonStr(it) } ?: "null").append(",\n")
            json.append("      \"methods\": [\n")

            txt.append("\n[").append(c.fqn).append(" extends ").append(c.superName?.replace('/', '.') ?: "Object").append("]\n")
            for ((mIdx, m) in visitMethods.withIndex()) {
                val calls = m.invokes.map { "${it.owner.substringAfterLast('/')}.${it.name}" }.distinct()
                json.append("        {\"name\": ").append(jsonStr(m.name))
                    .append(", \"desc\": ").append(jsonStr(m.desc))
                    .append(", \"calls\": [").append(calls.joinToString(", ") { jsonStr(it) }).append("]}")
                    .append(if (mIdx + 1 < visitMethods.size) "," else "").append('\n')

                txt.append("  ").append(m.name).append(m.desc)
                    .append(" -> ").append(calls.joinToString(", "))
                    .append('\n')
            }
            json.append("      ]\n")
            json.append("    }").append(if (cIdx + 1 < presentExtras.size) "," else "").append('\n')
        }
        json.append("  }\n}\n")

        Files.write(outDir.resolve("visitor-chain.json"), json.toString().toByteArray(StandardCharsets.UTF_8))
        Files.write(outDir.resolve("visitor-chain.txt"), txt.toString().toByteArray(StandardCharsets.UTF_8))
    }

    /**
     * `element-types.txt`, one line per constant, tab-separated:
     *   `T <holder> <field> <id> <debug> <class> <flags>` for an `IElementType` (`id` numbers the
     *   distinct objects in first-seen order: two fields holding one object share it; `class` is
     *   the constant's own class; `flags`: `t` `KtToken`, `m` `KtModifierKeywordToken`, `k`
     *   `KtKeywordToken`, `s` soft keyword, `-` none);
     *   `S <holder> <field> <id,id,...>` for a `TokenSet` (types in `getTypes()` order; an id `?debug`
     *   for a type that no holder field names).
     */
    private fun emitElementTypes(jarPath: Path, outDir: Path) {
        val loader = java.net.URLClassLoader(arrayOf(jarPath.toUri().toURL()), ClassLoader.getPlatformClassLoader())
        fun load(vararg names: String): Class<*>? = names.firstNotNullOfOrNull { n ->
            runCatching { Class.forName(n, true, loader) }.getOrNull()
        }
        fun intellij(rest: String): Class<*>? = load("com.intellij.$rest", "org.jetbrains.kotlin.com.intellij.$rest")
        val iElementType = intellij("psi.tree.IElementType") ?: error("IElementType not found")
        val tokenSet = intellij("psi.tree.TokenSet") ?: error("TokenSet not found")
        val ktToken = load("org.jetbrains.kotlin.lexer.KtToken")
        val modToken = load("org.jetbrains.kotlin.lexer.KtModifierKeywordToken")
        val kwToken = load("org.jetbrains.kotlin.lexer.KtKeywordToken")
        val tokenType = intellij("psi.TokenType")
        val holders = listOf(
            "KtTokens" to load("org.jetbrains.kotlin.lexer.KtTokens"),
            "KtNodeTypes" to load("org.jetbrains.kotlin.KtNodeTypes"),
            "KtStubElementTypes" to load("org.jetbrains.kotlin.psi.stubs.elements.KtStubElementTypes"),
            "KDocTokens" to load("org.jetbrains.kotlin.kdoc.lexer.KDocTokens"),
            "KDocElementTypes" to load("org.jetbrains.kotlin.kdoc.parser.KDocElementTypes"),
            "TokenType" to tokenType,
        )
        val ids = java.util.IdentityHashMap<Any, Int>()
        val types = StringBuilder()
        val sets = StringBuilder()
        val pendingSets = mutableListOf<Triple<String, String, Any>>()
        for ((holder, cls) in holders) {
            if (cls == null) continue
            val fields = cls.fields.filter { java.lang.reflect.Modifier.isStatic(it.modifiers) }.sortedBy { it.name }
            for (f in fields) {
                val v = runCatching { f.get(null) }.getOrNull() ?: continue
                if (iElementType.isInstance(v)) {
                    val id = ids.getOrPut(v) { ids.size }
                    var flags = ""
                    if (ktToken?.isInstance(v) == true) flags += "t"
                    if (modToken?.isInstance(v) == true) flags += "m"
                    if (kwToken?.isInstance(v) == true) {
                        flags += "k"
                        val soft = runCatching { kwToken.getMethod("isSoft").invoke(v) as Boolean }.getOrDefault(false)
                        if (soft) flags += "s"
                    }
                    types.append("T\t").append(holder).append('\t').append(f.name).append('\t').append(id)
                        .append('\t').append(v.toString()).append('\t').append(v.javaClass.simpleName)
                        .append('\t').append(flags.ifEmpty { "-" }).append('\n')
                } else if (tokenSet.isInstance(v)) {
                    pendingSets.add(Triple(holder, f.name, v))
                }
            }
        }
        for ((holder, name, v) in pendingSets) {
            @Suppress("UNCHECKED_CAST")
            val members = tokenSet.getMethod("getTypes").invoke(v) as Array<Any>
            sets.append("S\t").append(holder).append('\t').append(name).append('\t')
                .append(members.joinToString(",") { m -> ids[m]?.toString() ?: "?$m" }).append('\n')
        }
        Files.write(outDir.resolve("element-types.txt"), (types.toString() + sets.toString()).toByteArray(StandardCharsets.UTF_8))
    }

    private fun emitPsiUtils(classes: Map<String, ClassInfo>, version: String, outDir: Path) {
        val sb = StringBuilder()
        sb.append("# Public methods on KtPsiUtil and org.jetbrains.kotlin.psi.psiUtil.* for detekt ")
            .append(version).append('\n')

        val utilClasses = classes.values
            .filter { c ->
                c.internalName == "org/jetbrains/kotlin/psi/KtPsiUtil" ||
                    (c.internalName.startsWith("org/jetbrains/kotlin/psi/psiUtil/") && !c.simpleName.contains('$'))
            }
            .sortedBy { it.fqn }

        for (c in utilClasses) {
            val pubMethods = c.methods
                .filter { (it.access and ACC_PUBLIC) != 0 && (it.access and ACC_SYNTHETIC) == 0 && it.name != "<init>" }
                .sortedWith(compareBy({ it.name }, { it.desc }))
            if (pubMethods.isEmpty()) continue
            sb.append("\n[").append(c.fqn).append("]\n")
            for (m in pubMethods) {
                val mod = if ((m.access and ACC_STATIC) != 0) "static " else ""
                sb.append("  ").append(mod).append(m.name).append(m.desc).append('\n')
            }
        }
        Files.write(outDir.resolve("psi-utils.txt"), sb.toString().toByteArray(StandardCharsets.UTF_8))
    }

    private fun firstParamClassInternal(desc: String): String? {
        if (!desc.startsWith("(L")) return null
        val semi = desc.indexOf(';', 2)
        return if (semi > 2) desc.substring(2, semi) else null
    }

    private fun jsonStr(s: String): String {
        val sb = StringBuilder("\"")
        for (c in s) {
            when (c) {
                '\\' -> sb.append("\\\\")
                '"' -> sb.append("\\\"")
                '\n' -> sb.append("\\n")
                '\r' -> sb.append("\\r")
                '\t' -> sb.append("\\t")
                else -> sb.append(c)
            }
        }
        sb.append('"')
        return sb.toString()
    }

    // ---- Minimal JVM .class reader (supports Java 8..21, classfile versions 52..65) ----

    private sealed class CpEntry {
        data class Utf8(val value: String) : CpEntry()
        data class ClassRef(val nameIdx: Int) : CpEntry()
        data class NameAndType(val nameIdx: Int, val descIdx: Int) : CpEntry()
        data class MemberRef(val classIdx: Int, val natIdx: Int) : CpEntry()
        object Other : CpEntry()
    }

    private fun parseClass(bytes: ByteArray): ClassInfo {
        val dis = DataInputStream(ByteArrayInputStream(bytes))
        val magic = dis.readInt()
        require(magic == 0xCAFEBABE.toInt()) { "not a class file" }
        dis.readUnsignedShort() // minor
        dis.readUnsignedShort() // major

        val cpCount = dis.readUnsignedShort()
        val cp = arrayOfNulls<CpEntry>(cpCount)
        var i = 1
        while (i < cpCount) {
            when (val tag = dis.readUnsignedByte()) {
                1 -> cp[i] = CpEntry.Utf8(dis.readUTF())
                3, 4 -> { dis.skipBytes(4); cp[i] = CpEntry.Other }
                5, 6 -> { dis.skipBytes(8); cp[i] = CpEntry.Other; i++ } // occupies 2 slots
                7 -> cp[i] = CpEntry.ClassRef(dis.readUnsignedShort())
                8, 16, 19, 20 -> { dis.skipBytes(2); cp[i] = CpEntry.Other }
                9, 10, 11 -> cp[i] = CpEntry.MemberRef(dis.readUnsignedShort(), dis.readUnsignedShort())
                12 -> cp[i] = CpEntry.NameAndType(dis.readUnsignedShort(), dis.readUnsignedShort())
                15 -> { dis.skipBytes(3); cp[i] = CpEntry.Other }
                17, 18 -> { dis.skipBytes(4); cp[i] = CpEntry.Other }
                else -> error("Unknown constant pool tag $tag at index $i")
            }
            i++
        }

        fun utf8(idx: Int): String = (cp[idx] as? CpEntry.Utf8)?.value ?: ""
        fun className(idx: Int): String = (cp[idx] as? CpEntry.ClassRef)?.let { utf8(it.nameIdx) } ?: ""

        val access = dis.readUnsignedShort()
        val thisClass = className(dis.readUnsignedShort())
        val superIdx = dis.readUnsignedShort()
        val superClass = if (superIdx == 0) null else className(superIdx)

        val ifaceCount = dis.readUnsignedShort()
        val interfaces = List(ifaceCount) { className(dis.readUnsignedShort()) }

        // Skip fields
        val fieldCount = dis.readUnsignedShort()
        repeat(fieldCount) {
            dis.skipBytes(6)
            skipAttributes(dis)
        }

        // Read methods
        val methodCount = dis.readUnsignedShort()
        val methods = mutableListOf<MethodInfo>()
        repeat(methodCount) {
            val mAccess = dis.readUnsignedShort()
            val mName = utf8(dis.readUnsignedShort())
            val mDesc = utf8(dis.readUnsignedShort())
            val attrCount = dis.readUnsignedShort()
            var invokes: List<InvokeTarget> = emptyList()
            repeat(attrCount) {
                val attrName = utf8(dis.readUnsignedShort())
                val attrLen = dis.readInt()
                if (attrName == "Code") {
                    val codeAttr = ByteArray(attrLen)
                    dis.readFully(codeAttr)
                    invokes = scanCodeInvokes(codeAttr, cp)
                } else {
                    dis.skipBytes(attrLen)
                }
            }
            methods.add(MethodInfo(mAccess, mName, mDesc, invokes))
        }

        return ClassInfo(thisClass, access, superClass, interfaces, methods)
    }

    private fun skipAttributes(dis: DataInputStream) {
        val count = dis.readUnsignedShort()
        repeat(count) {
            dis.readUnsignedShort()
            val len = dis.readInt()
            dis.skipBytes(len)
        }
    }

    private fun scanCodeInvokes(codeAttr: ByteArray, cp: Array<CpEntry?>): List<InvokeTarget> {
        val dis = DataInputStream(ByteArrayInputStream(codeAttr))
        dis.readUnsignedShort() // max_stack
        dis.readUnsignedShort() // max_locals
        val codeLen = dis.readInt()
        val code = ByteArray(codeLen)
        dis.readFully(code)

        fun u2(offset: Int): Int =
            ((code[offset].toInt() and 0xFF) shl 8) or (code[offset + 1].toInt() and 0xFF)

        fun s4(offset: Int): Int =
            ((code[offset].toInt() and 0xFF) shl 24) or
                ((code[offset + 1].toInt() and 0xFF) shl 16) or
                ((code[offset + 2].toInt() and 0xFF) shl 8) or
                (code[offset + 3].toInt() and 0xFF)

        fun utf8(idx: Int): String = (cp.getOrNull(idx) as? CpEntry.Utf8)?.value ?: ""
        fun className(idx: Int): String = (cp.getOrNull(idx) as? CpEntry.ClassRef)?.let { utf8(it.nameIdx) } ?: ""

        val out = mutableListOf<InvokeTarget>()
        var pc = 0
        while (pc < codeLen) {
            val op = code[pc].toInt() and 0xFF
            when (op) {
                0xB6, 0xB7, 0xB8, 0xB9 -> {
                    val opName = when (op) {
                        0xB6 -> "invokevirtual"
                        0xB7 -> "invokespecial"
                        0xB8 -> "invokestatic"
                        else -> "invokeinterface"
                    }
                    val idx = u2(pc + 1)
                    val ref = cp.getOrNull(idx) as? CpEntry.MemberRef
                    if (ref != null) {
                        val owner = className(ref.classIdx)
                        val nat = cp.getOrNull(ref.natIdx) as? CpEntry.NameAndType
                        if (nat != null) {
                            out.add(InvokeTarget(opName, owner, utf8(nat.nameIdx), utf8(nat.descIdx)))
                        }
                    }
                    pc += if (op == 0xB9) 5 else 3
                }
                0xAA -> { // tableswitch
                    val pad = (4 - ((pc + 1) % 4)) % 4
                    val base = pc + 1 + pad
                    val low = s4(base + 4)
                    val high = s4(base + 8)
                    val count = (high - low + 1).coerceAtLeast(0)
                    pc = base + 12 + count * 4
                }
                0xAB -> { // lookupswitch
                    val pad = (4 - ((pc + 1) % 4)) % 4
                    val base = pc + 1 + pad
                    val npairs = s4(base + 4).coerceAtLeast(0)
                    pc = base + 8 + npairs * 8
                }
                0xC4 -> { // wide
                    val nextOp = code[pc + 1].toInt() and 0xFF
                    pc += if (nextOp == 0x84) 6 else 4
                }
                in 0x00..0x0F, in 0x1A..0x35, in 0x3B..0x83, in 0x85..0x98,
                in 0xAC..0xB1, 0xBE, 0xBF, 0xC2, 0xC3 -> pc += 1
                0x10, 0x12, in 0x15..0x19, in 0x36..0x3A, 0xA9, 0xBC -> pc += 2
                0x11, 0x13, 0x14, 0x84, in 0x99..0xA8, in 0xB2..0xB5,
                0xBB, 0xBD, 0xC0, 0xC1, 0xC6, 0xC7 -> pc += 3
                0xC5 -> pc += 4
                0xBA, 0xC8, 0xC9 -> pc += 5
                else -> break
            }
        }
        return out
    }
}
