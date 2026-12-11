import com.intellij.openapi.util.Disposer
import com.intellij.openapi.util.TextRange
import com.intellij.psi.PsiElement
import com.intellij.psi.PsiFileFactory
import com.intellij.psi.impl.PsiFileFactoryImpl
import com.intellij.psi.util.PsiTreeUtil
import com.intellij.testFramework.LightVirtualFile
import org.jetbrains.kotlin.cli.common.messages.MessageCollector
import org.jetbrains.kotlin.cli.jvm.compiler.EnvironmentConfigFiles
import org.jetbrains.kotlin.cli.jvm.compiler.KotlinCoreEnvironment
import org.jetbrains.kotlin.config.CompilerConfiguration
import org.jetbrains.kotlin.config.CompilerConfigurationKey
import org.jetbrains.kotlin.idea.KotlinLanguage
import org.jetbrains.kotlin.lexer.KtTokens
import org.jetbrains.kotlin.psi.*
import org.jetbrains.kotlin.psi.psiUtil.anyDescendantOfType
import org.jetbrains.kotlin.psi.psiUtil.collectDescendantsOfType
import org.jetbrains.kotlin.psi.psiUtil.containingClass
import org.jetbrains.kotlin.psi.psiUtil.getSuperNames
import org.jetbrains.kotlin.psi.psiUtil.isAncestor
import org.jetbrains.kotlin.psi.psiUtil.isInImportDirective
import org.jetbrains.kotlin.psi.psiUtil.referenceExpression
import org.jetbrains.kotlin.resolve.calls.util.getCalleeExpressionIfAny
import org.jetbrains.kotlin.psi.psiUtil.containingClassOrObject
import org.jetbrains.kotlin.psi.psiUtil.findDescendantOfType
import org.jetbrains.kotlin.psi.psiUtil.getCallNameExpression
import org.jetbrains.kotlin.psi.psiUtil.getNonStrictParentOfType
import org.jetbrains.kotlin.psi.psiUtil.getQualifiedExpressionForSelector
import org.jetbrains.kotlin.psi.psiUtil.getStrictParentOfType
import org.jetbrains.kotlin.psi.psiUtil.isAbstract
import org.jetbrains.kotlin.psi.psiUtil.isPrivate
import org.jetbrains.kotlin.psi.psiUtil.isProtected
import org.jetbrains.kotlin.psi.psiUtil.isPublic
import org.jetbrains.kotlin.psi.psiUtil.parents
import org.jetbrains.kotlin.psi.psiUtil.parentsWithSelf
import org.jetbrains.kotlin.psi.psiUtil.visibilityModifierType
import org.jetbrains.kotlin.psi.psiUtil.visibilityModifierTypeOrDefault
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.Paths
import java.util.IdentityHashMap
import java.util.TreeMap

/**
 * Dumps the real Kotlin compiler PSI tree and Tier-1 / Tier-2 member values for `.kt` files
 * in a deterministic line-based golden format (`members-v1`).
 *
 * Usage:
 *   MembersDump [--out DIR] [--skip-errors] [--list FILE] FILE...
 *
 * When `--out DIR` is passed, writes `DIR/<basename-without-.kt>.members` for each input file.
 * Otherwise writes to stdout.
 */
object MembersDump {
    @JvmStatic
    fun main(args: Array<String>) {
        var outDir: Path? = null
        var skipErrors = false
        val files = mutableListOf<Path>()

        var i = 0
        while (i < args.size) {
            when (args[i]) {
                "--out", "-out" -> {
                    outDir = Paths.get(args[++i])
                }
                "--skip-errors" -> {
                    skipErrors = true
                }
                "--list", "-list" -> {
                    Files.readAllLines(Paths.get(args[++i]), StandardCharsets.UTF_8)
                        .map { it.trim() }
                        .filter { it.isNotEmpty() && !it.startsWith("#") }
                        .forEach { files.add(Paths.get(it)) }
                }
                else -> files.add(Paths.get(args[i]))
            }
            i++
        }

        val disposable = Disposer.newDisposable()
        try {
            val cfg = CompilerConfiguration::class.java.getDeclaredConstructor().newInstance()
            setSilentMessageCollector(cfg)
            val env = KotlinCoreEnvironment.createForProduction(
                disposable,
                cfg,
                EnvironmentConfigFiles.JVM_CONFIG_FILES,
            )
            val factory = PsiFileFactory.getInstance(env.project) as PsiFileFactoryImpl

            for (path in files) {
                val rawBytes = Files.readAllBytes(path)
                var src = String(rawBytes, StandardCharsets.UTF_8)
                if (src.startsWith("\uFEFF")) src = src.substring(1)
                src = src.replace("\r\n", "\n").replace('\r', '\n')

                val fileName = path.fileName.toString()
                val vf = LightVirtualFile(fileName, KotlinLanguage.INSTANCE, src)
                val ktFile = factory.trySetupPsiForFile(vf, KotlinLanguage.INSTANCE, true, false) as KtFile
                val hasErrors = PsiTreeUtil.hasErrorElements(ktFile)
                if (skipErrors && hasErrors) {
                    continue
                }

                val rendered = dumpFile(ktFile, fileName, src.length, hasErrors)
                if (outDir != null) {
                    val stem = fileName.removeSuffix(".kt").removeSuffix(".kts")
                    val outPath = outDir.resolve("$stem.members")
                    Files.createDirectories(outPath.parent)
                    Files.write(outPath, rendered.toByteArray(StandardCharsets.UTF_8))
                } else {
                    print(rendered)
                }
            }
        } finally {
            Disposer.dispose(disposable)
        }
    }

    @Suppress("UNCHECKED_CAST")
    private fun setSilentMessageCollector(cfg: CompilerConfiguration) {
        val keyClass = listOf(
            "org.jetbrains.kotlin.config.CommonConfigurationKeys",
            "org.jetbrains.kotlin.cli.common.CLIConfigurationKeys",
        ).firstNotNullOfOrNull { name ->
            runCatching { Class.forName(name) }.getOrNull()
        } ?: return
        val field = runCatching { keyClass.getField("MESSAGE_COLLECTOR_KEY") }.getOrNull() ?: return
        val key = field.get(null) as? CompilerConfigurationKey<MessageCollector> ?: return
        cfg.put(key, MessageCollector.NONE)
    }

    private fun dumpFile(ktFile: KtFile, fileName: String, utf16Len: Int, hasErrors: Boolean): String {
        val nodes = mutableListOf<KtElement>()
        val others = mutableListOf<PsiElement>()
        val ids = IdentityHashMap<PsiElement, Int>()

        fun collect(el: PsiElement) {
            if (el is KtElement) {
                ids[el] = nodes.size
                nodes.add(el)
            } else {
                others.add(el)
            }
            var child = el.firstChild
            while (child != null) {
                collect(child)
                child = child.nextSibling
            }
        }
        collect(ktFile)

        fun ref(el: PsiElement?): String {
            if (el == null) return "null"
            val id = ids[el]
            return if (id != null) "#$id" else "?${el.javaClass.simpleName}"
        }

        fun refList(list: List<PsiElement?>): String =
            list.joinToString(",", "[", "]") { ref(it) }

        fun leafInfo(el: PsiElement?): String {
            if (el == null) return "null"
            val r = el.textRange
            return "leaf(${r.startOffset}..${r.endOffset},${quote(el.text, 80)})"
        }

        val sb = StringBuilder()
        sb.append("# members-v1 file=").append(fileName)
            .append(" utf16_len=").append(utf16Len)
            .append(" nodes=").append(nodes.size)
            .append(" errors=").append(hasErrors)
            .append('\n')

        val sortedModTokens = KtTokens.MODIFIER_KEYWORDS_ARRAY.sortedBy { it.toString() }

        for ((id, el) in nodes.withIndex()) {
            val range = el.textRange
            val parentStr = if (el === ktFile) "-1" else ref(el.parent)
            val childIds = el.children.filterIsInstance<KtElement>().map { ref(it) }
            val text = el.text
            val hash = fnv1a64(text.toByteArray(StandardCharsets.UTF_8))

            sb.append('#').append(id)
                .append(' ').append(el.javaClass.simpleName)
                .append(' ').append(range.startOffset).append("..").append(range.endOffset)
                .append(" parent=").append(parentStr)
                .append(" children=").append(childIds.joinToString(",", "[", "]"))
                .append(" hash=").append(hash)
                .append(" text=").append(quote(text, 80))
                .append('\n')

            val m = TreeMap<String, String>()

            // Common KtElement members
            if (el.containingKtFile !== ktFile) {
                m["containingKtFile"] = ref(el.containingKtFile)
            }
            m["parents"] = el.parents.map { ref(it) }.joinToString(",", "[", "]")
            m["parentsWithSelf"] = el.parentsWithSelf.map { ref(it) }.joinToString(",", "[", "]")

            el.getStrictParentOfType<KtClassOrObject>()?.let { m["strictParent.KtClassOrObject"] = ref(it) }
            el.getNonStrictParentOfType<KtClassOrObject>()?.let { m["nonStrictParent.KtClassOrObject"] = ref(it) }
            el.getStrictParentOfType<KtNamedFunction>()?.let { m["strictParent.KtNamedFunction"] = ref(it) }
            el.getNonStrictParentOfType<KtNamedFunction>()?.let { m["nonStrictParent.KtNamedFunction"] = ref(it) }
            PsiTreeUtil.getParentOfType(el, KtClassOrObject::class.java)?.let {
                m["psiTreeUtil.getParentOfType.KtClassOrObject"] = ref(it)
            }
            PsiTreeUtil.getParentOfType(el, KtClassOrObject::class.java, false)?.let {
                m["psiTreeUtil.getParentOfTypeNonStrict.KtClassOrObject"] = ref(it)
            }

            // Descendant queries on key container / declaration / block nodes
            if (el is KtFile || el is KtClassOrObject || el is KtNamedFunction || el is KtProperty || el is KtBlockExpression) {
                val calls = el.collectDescendantsOfType<KtCallExpression>()
                m["desc.KtCallExpression.count"] = calls.size.toString()
                m["desc.KtCallExpression.any"] = el.anyDescendantOfType<KtCallExpression>().toString()
                m["desc.KtCallExpression.first"] = ref(el.findDescendantOfType<KtCallExpression>())
                m["desc.KtNamedFunction.count"] = el.collectDescendantsOfType<KtNamedFunction>().size.toString()
                m["desc.KtProperty.count"] = el.collectDescendantsOfType<KtProperty>().size.toString()
                m["desc.KtClass.count"] = el.collectDescendantsOfType<KtClass>().size.toString()
                m["desc.KtReferenceExpression.count"] = el.collectDescendantsOfType<KtReferenceExpression>().size.toString()
                m["desc.KtReturnExpression.count"] = el.collectDescendantsOfType<KtReturnExpression>().size.toString()
                m["psiTreeUtil.collectElementsOfType.KtCallExpression.count"] =
                    PsiTreeUtil.collectElementsOfType(el, KtCallExpression::class.java).size.toString()
                m["psiTreeUtil.collectElementsOfType.KtNamedFunction.count"] =
                    PsiTreeUtil.collectElementsOfType(el, KtNamedFunction::class.java).size.toString()
            }

            // KtFile
            if (el is KtFile) {
                m["file.name"] = quote(el.name, 200)
                m["packageFqName"] = quote(el.packageFqName.asString(), 200)
                m["packageDirective"] = ref(el.packageDirective)
                m["importList"] = ref(el.importList)
                m["importDirectives"] = refList(el.importDirectives)
                m["isScript"] = el.isScript().toString()
            }

            // KtPackageDirective
            if (el is KtPackageDirective) {
                m["fqName"] = quote(el.fqName.asString(), 200)
                m["qualifiedName"] = quote(el.qualifiedName, 200)
            }

            // KtImportDirective
            if (el is KtImportDirective) {
                m["importPath"] = nullableQuote(el.importPath?.toString())
                m["importPath.pathStr"] = nullableQuote(el.importPath?.pathStr)
                m["importedFqName"] = nullableQuote(el.importedFqName?.asString())
                m["importedFqName.shortName"] = nullableQuote(
                    el.importedFqName?.takeIf { !it.isRoot }?.shortName()?.asString(),
                )
                m["importedFqName.parent"] = nullableQuote(
                    el.importedFqName?.takeIf { !it.isRoot }?.parent()?.asString(),
                )
                m["importedReference"] = ref(el.importedReference)
                m["aliasName"] = nullableQuote(el.aliasName)
                m["isAllUnder"] = el.isAllUnder.toString()
            }

            // KtDeclarationContainer
            if (el is KtDeclarationContainer) {
                m["declarations"] = refList(el.declarations)
            }

            // KtAnnotated
            if (el is KtAnnotated) {
                m["annotationEntries"] = refList(el.annotationEntries)
            }

            // KtModifierListOwner
            if (el is KtModifierListOwner) {
                m["modifierList"] = ref(el.modifierList)
                val present = sortedModTokens.filter { el.hasModifier(it) }.map { it.toString() }
                m["modifiers"] = present.joinToString(",", "[", "]")
                m["isPrivate"] = el.isPrivate().toString()
                m["isInternal"] = el.hasModifier(KtTokens.INTERNAL_KEYWORD).toString()
                m["isProtected"] = el.isProtected().toString()
                // psiUtil's `isPublic` (what rules call): false for a local declaration.
                m["isPublic"] = el.isPublic.toString()
                m["isAbstract"] = el.hasModifier(KtTokens.ABSTRACT_KEYWORD).toString()
                m["visibilityModifierType"] = el.visibilityModifierType()?.toString() ?: "null"
            }

            // KtDeclaration
            if (el is KtDeclaration) {
                m["containingClassOrObject"] = ref(el.containingClassOrObject)
            }

            // KtNamedDeclaration
            if (el is KtNamedDeclaration) {
                m["name"] = nullableQuote(el.name)
                m["nameIdentifier"] = leafInfo(el.nameIdentifier)
                m["fqName"] = nullableQuote(el.fqName?.asString())
            }

            // KtClassOrObject
            if (el is KtClassOrObject) {
                m["body"] = ref(el.body)
                m["primaryConstructor"] = ref(el.primaryConstructor)
                m["secondaryConstructors"] = refList(el.secondaryConstructors)
                m["superTypeListEntries"] = refList(el.superTypeListEntries)
                m["isLocal"] = el.isLocal.toString()
                m["isTopLevel"] = el.isTopLevel().toString()
            }

            // KtClass
            if (el is KtClass) {
                m["isAbstract"] = el.isAbstract().toString()
                m["isInterface"] = el.isInterface().toString()
                m["isEnum"] = el.isEnum().toString()
                m["isData"] = el.isData().toString()
                m["isSealed"] = el.isSealed().toString()
                m["isAnnotation"] = el.isAnnotation().toString()
                m["isInner"] = el.isInner().toString()
                m["isValue"] = el.isValue().toString()
            }

            // KtObjectDeclaration
            if (el is KtObjectDeclaration) {
                m["isCompanion"] = el.isCompanion().toString()
                m["isObjectLiteral"] = el.isObjectLiteral().toString()
                m["isData"] = el.isData().toString()
            }

            // KtCallableDeclaration
            if (el is KtCallableDeclaration) {
                m["valueParameters"] = refList(el.valueParameters)
                m["valueParameterList"] = ref(el.valueParameterList)
                m["typeReference"] = ref(el.typeReference)
                m["receiverTypeReference"] = ref(el.receiverTypeReference)
                m["isExtension"] = (el.receiverTypeReference != null).toString()
            }

            // KtDeclarationWithBody
            if (el is KtDeclarationWithBody) {
                m["hasBody"] = el.hasBody().toString()
                m["hasBlockBody"] = el.hasBlockBody().toString()
                m["bodyExpression"] = ref(el.bodyExpression)
                m["bodyBlockExpression"] = ref(el.bodyBlockExpression)
            }

            // KtNamedFunction
            if (el is KtNamedFunction) {
                m["isLocal"] = el.isLocal.toString()
                m["isTopLevel"] = el.isTopLevel.toString()
            }

            // KtProperty
            if (el is KtProperty) {
                m["isVar"] = el.isVar.toString()
                m["isMember"] = el.isMember.toString()
                m["isLocal"] = el.isLocal.toString()
                m["isTopLevel"] = el.isTopLevel.toString()
                m["hasInitializer"] = el.hasInitializer().toString()
                m["initializer"] = ref(el.initializer)
                m["hasDelegate"] = el.hasDelegate().toString()
                m["delegate"] = ref(el.delegate)
                m["delegateExpression"] = ref(el.delegateExpression)
                m["getter"] = ref(el.getter)
                m["setter"] = ref(el.setter)
            }

            // KtPropertyAccessor
            if (el is KtPropertyAccessor) {
                m["isGetter"] = el.isGetter.toString()
                m["isSetter"] = el.isSetter.toString()
                m["parameter"] = ref(el.parameter)
            }

            // KtPropertyDelegate
            if (el is KtPropertyDelegate) {
                m["expression"] = ref(el.expression)
            }

            // KtParameter
            if (el is KtParameter) {
                m["hasDefaultValue"] = el.hasDefaultValue().toString()
                m["defaultValue"] = ref(el.defaultValue)
                m["hasValOrVar"] = el.hasValOrVar().toString()
                m["isMutable"] = el.isMutable.toString()
            }

            // KtAnnotationEntry
            if (el is KtAnnotationEntry) {
                m["shortName"] = nullableQuote(el.shortName?.asString())
                m["typeReference"] = ref(el.typeReference)
            }

            // KtTypeReference
            if (el is KtTypeReference) {
                m["typeElement"] = ref(el.typeElement)
            }

            // KtNullableType
            if (el is KtNullableType) {
                m["innerType"] = ref(el.innerType)
            }

            // KtUserType
            if (el is KtUserType) {
                m["referencedName"] = nullableQuote(el.referencedName)
                m["qualifier"] = ref(el.qualifier)
                m["typeArguments"] = refList(el.typeArguments)
            }

            // KtTypeProjection
            if (el is KtTypeProjection) {
                m["typeReference"] = ref(el.typeReference)
            }

            // KtSuperTypeListEntry
            if (el is KtSuperTypeListEntry) {
                m["typeReference"] = ref(el.typeReference)
                m["typeAsUserType"] = ref(el.typeAsUserType)
            }

            // KtDelegatedSuperTypeEntry
            if (el is KtDelegatedSuperTypeEntry) {
                m["delegateExpression"] = ref(el.delegateExpression)
            }

            // KtCallElement (KtCallExpression, KtAnnotationEntry, KtSuperTypeCallEntry, KtConstructorDelegationCall)
            if (el is KtCallElement) {
                m["calleeExpression"] = ref(el.calleeExpression)
                m["valueArgumentList"] = ref(el.valueArgumentList)
                m["valueArguments"] = refList(el.valueArguments.map { it.asElement() })
                m["lambdaArguments"] = refList(el.lambdaArguments)
                m["typeArguments"] = refList(el.typeArguments)
            }

            // KtCallExpression
            if (el is KtCallExpression) {
                m["callNameExpression"] = ref(el.getCallNameExpression())
            }

            // KtValueArgument (includes KtLambdaArgument)
            if (el is KtValueArgument) {
                m["argumentExpression"] = ref(el.getArgumentExpression())
                m["argumentName"] = nullableQuote(el.getArgumentName()?.asName?.asString())
                m["isNamed"] = el.isNamed().toString()
                m["isSpread"] = el.isSpread.toString()
                m["asElement"] = ref(el.asElement())
            }

            // KtLambdaArgument
            if (el is KtLambdaArgument) {
                m["lambdaExpression"] = ref(el.getLambdaExpression())
            }

            // KtLambdaExpression
            if (el is KtLambdaExpression) {
                m["functionLiteral"] = ref(el.functionLiteral)
                m["valueParameters"] = refList(el.valueParameters)
                m["bodyExpression"] = ref(el.bodyExpression)
            }

            // KtQualifiedExpression (KtDotQualifiedExpression, KtSafeQualifiedExpression)
            if (el is KtQualifiedExpression) {
                m["receiverExpression"] = ref(el.receiverExpression)
                m["selectorExpression"] = ref(el.selectorExpression)
            }

            // KtSimpleNameExpression (KtNameReferenceExpression, KtOperationReferenceExpression, ...)
            if (el is KtSimpleNameExpression) {
                m["referencedName"] = quote(el.getReferencedName(), 200)
            }

            // KtBinaryExpression
            if (el is KtBinaryExpression) {
                m["left"] = ref(el.left)
                m["right"] = ref(el.right)
                m["operationToken"] = el.operationToken.toString()
                m["operationReference"] = ref(el.operationReference)
            }

            // KtBinaryExpressionWithTypeRHS
            if (el is KtBinaryExpressionWithTypeRHS) {
                m["left"] = ref(el.left)
                m["right"] = ref(el.right)
                m["operationReference"] = ref(el.operationReference)
            }

            // KtIsExpression
            if (el is KtIsExpression) {
                m["leftHandSide"] = ref(el.leftHandSide)
                m["typeReference"] = ref(el.typeReference)
                m["isNegated"] = el.isNegated.toString()
            }

            // KtUnaryExpression (KtPrefixExpression, KtPostfixExpression)
            if (el is KtUnaryExpression) {
                m["baseExpression"] = ref(el.baseExpression)
                m["operationToken"] = el.operationToken.toString()
                m["operationReference"] = ref(el.operationReference)
            }

            // KtBlockExpression
            if (el is KtBlockExpression) {
                m["statements"] = refList(el.statements)
            }

            // KtIfExpression
            if (el is KtIfExpression) {
                m["condition"] = ref(el.condition)
                m["then"] = ref(el.then)
                m["else"] = ref(el.`else`)
            }

            // KtWhileExpressionBase (while, do-while)
            if (el is KtWhileExpressionBase) {
                m["condition"] = ref(el.condition)
            }

            // KtWhenExpression
            if (el is KtWhenExpression) {
                m["subjectExpression"] = ref(el.subjectExpression)
                m["entries"] = refList(el.entries)
            }

            // KtWhenEntry
            if (el is KtWhenEntry) {
                m["isElse"] = el.isElse.toString()
                m["conditions"] = refList(el.conditions.toList())
                m["expression"] = ref(el.expression)
            }

            // KtReturnExpression
            if (el is KtReturnExpression) {
                m["returnedExpression"] = ref(el.returnedExpression)
                m["labelName"] = nullableQuote(el.getLabelName())
            }

            // KtParenthesizedExpression
            if (el is KtParenthesizedExpression) {
                m["expression"] = ref(el.expression)
            }

            // KtTryExpression
            if (el is KtTryExpression) {
                m["tryBlock"] = ref(el.tryBlock)
                m["catchClauses"] = refList(el.catchClauses)
                m["finallyBlock"] = ref(el.finallyBlock)
            }

            // KtCatchClause
            if (el is KtCatchClause) {
                m["catchParameter"] = ref(el.catchParameter)
                m["catchBody"] = ref(el.catchBody)
            }

            // KtFinallySection
            if (el is KtFinallySection) {
                m["finalExpression"] = ref(el.finalExpression)
            }

            // KtStringTemplateExpression
            if (el is KtStringTemplateExpression) {
                m["entries"] = refList(el.entries.toList())
                m["hasInterpolation"] = el.hasInterpolation().toString()
            }

            // Tier-2 expression helpers (emit only when interesting to keep goldens compact)
            if (el is KtExpression) {
                el.getQualifiedExpressionForSelector()?.let {
                    m["qualifiedExpressionForSelector"] = ref(it)
                }
                val deparen = KtPsiUtil.safeDeparenthesize(el)
                if (deparen !== el) {
                    m["safeDeparenthesize"] = ref(deparen)
                }
            }


            // ---- E3 rows (additive): members the corpus rules reach.
            e3Members(el, ktFile, nodes, others, m, ::ref, ::refList, ::leafInfo)

            for ((k, v) in m) {
                sb.append("  ").append(k).append('=').append(v).append('\n')
            }
        }
        return sb.toString()
    }


    /** `#a..#b` runs of consecutive ids, `[#1,#4..#9]`. */
    private fun idRuns(idx: List<Int>): String {
        val out = mutableListOf<String>()
        var i = 0
        while (i < idx.size) {
            var j = i
            while (j + 1 < idx.size && idx[j + 1] == idx[j] + 1) j++
            out.add(if (j > i) "#${idx[i]}..#${idx[j]}" else "#${idx[i]}")
            i = j + 1
        }
        return out.joinToString(",", "[", "]")
    }

    private fun e3Members(
        el: KtElement,
        ktFile: KtFile,
        nodes: List<KtElement>,
        others: List<PsiElement>,
        m: TreeMap<String, String>,
        ref: (PsiElement?) -> String,
        refList: (List<PsiElement?>) -> String,
        leafInfo: (PsiElement?) -> String,
    ) {
        el.containingClass()?.let { m["containingClass"] = ref(it) }
        m["isAncestor"] = idRuns(nodes.indices.filter { el.isAncestor(nodes[it]) })
        m["isAncestor.strict"] = idRuns(nodes.indices.filter { el.isAncestor(nodes[it], true) })
        m["isAncestor.others"] = others.count { el.isAncestor(it) }.toString() + "/" + others.count { el.isAncestor(it, true) }
        m["textOffset"] = el.textOffset.toString()
        val text = el.text
        m["textMatches"] = listOf(el.textMatches(text), el.textMatches(text.dropLast(1)), el.textMatches(text + "x")).joinToString(",")
        m["textContains"] = listOf(el.textContains('\n'), el.textContains('a')).joinToString(",")
        // TextRange.contains(Int) and contains(TextRange) (e3 run-time stops), on the element's range.
        val r = el.textRange
        m["textRange.contains"] = listOf(r.startOffset - 1, r.startOffset, r.endOffset - 1, r.endOffset).joinToString(",") { r.contains(it).toString() }
        val pr = if (el is KtFile) r else el.parent.textRange
        val ranges = listOf(r, pr, TextRange(r.startOffset, r.startOffset), TextRange(r.endOffset, r.endOffset + 1), TextRange(minOf(r.startOffset + 1, r.endOffset), r.endOffset))
        m["textRange.containsRange"] = ranges.joinToString(",") { r.contains(it).toString() } + ";" + pr.contains(r)
        el.getCalleeExpressionIfAny()?.let { m["getCalleeExpressionIfAny"] = ref(it) }
        if (el is KtExpression) {
            el.referenceExpression()?.let { m["referenceExpression()"] = ref(it) }
            if (el.isInImportDirective()) m["isInImportDirective"] = "true"
            val dep = KtPsiUtil.deparenthesize(el)
            if (dep !== el) m["KtPsiUtil.deparenthesize"] = ref(dep)
        }
        if (el is KtDeclaration) {
            m["KtPsiUtil.isLocal"] = KtPsiUtil.isLocal(el).toString()
        }
        if (el is KtNamedDeclaration) {
            el.nameIdentifier?.let { m["nameIdentifier.textOffset"] = it.textOffset.toString() }
        }
        m["PsiTreeUtil.findChildrenOfType.KtCallExpression"] = refList(PsiTreeUtil.findChildrenOfType(el, KtCallExpression::class.java).toList())
        m["PsiTreeUtil.findChildrenOfType.KtNamedFunction"] = refList(PsiTreeUtil.findChildrenOfType(el, KtNamedFunction::class.java).toList())

        if (el is KtConstructor<*>) m["KtConstructor.getContainingClassOrObject"] = ref(el.getContainingClassOrObject())
        if (el is KtClassOrObject) {
            m["primaryConstructorParameters"] = refList(el.primaryConstructorParameters)
            m["companionObjects"] = refList(el.companionObjects)
            m["allConstructors"] = refList(el.allConstructors)
            m["primaryConstructorParameterList"] = ref(el.getPrimaryConstructorParameterList())
            m["superNames"] = el.getSuperNames().joinToString(",", "[", "]") { quote(it, 200) }
        }
        if (el is KtClassBody) {
            m["properties"] = refList(el.properties)
        }
        if (el is KtParameter) {
            m["ownerFunction"] = ref(el.ownerFunction)
            // Only the 2.x compiler has it.
            el.javaClass.methods.firstOrNull { it.name == "getOwnerDeclaration" && it.parameterCount == 0 }?.let {
                m["ownerDeclaration"] = ref(it.invoke(el) as PsiElement?)
            }
            m["destructuringDeclaration"] = ref(el.destructuringDeclaration)
            m["isLoopParameter"] = el.isLoopParameter.toString()
        }
        if (el is KtParameterList) {
            m["parameters"] = refList(el.parameters)
        }
        if (el is KtImportList) {
            m["imports"] = refList(el.imports)
        }
        if (el is KtFile) {
            m["fileAnnotationList"] = ref(el.fileAnnotationList)
            val len = el.textLength
            val runs = mutableListOf<String>()
            var last = ""
            for (i in 0..len) {
                val leaf = el.findElementAt(i)
                val s = if (leaf == null) "null" else "${leaf.textRange.startOffset}..${leaf.textRange.endOffset}"
                if (s != last) runs.add(s)
                last = s
            }
            m["findElementAt"] = runs.joinToString(",", "[", "]")
        }
        if (el is KtCallableReferenceExpression) {
            m["callableReference"] = ref(el.callableReference)
        }
        if (el is KtUserType) {
            m["typeArgumentsAsTypes"] = refList(el.typeArgumentsAsTypes)
        }
        if (el is KtWhenEntry) {
            m["arrow"] = leafInfo(el.arrow)
            m["elseKeyword"] = leafInfo(el.elseKeyword)
        }
        if (el is KtValueArgument) {
            m["argumentNameElement"] = ref(el.getArgumentName() as PsiElement?)
            m["argumentName.identifier"] = nullableQuote(el.getArgumentName()?.asName?.identifier)
        }
        if (el is KtValueArgumentName) {
            m["asName"] = quote(el.asName.asString(), 200)
            m["referenceExpression"] = ref(el.referenceExpression)
        }
    }

    private fun fnv1a64(bytes: ByteArray): String {
        var h: ULong = 0xcbf29ce484222325uL
        for (b in bytes) {
            h = h xor b.toUByte().toULong()
            h *= 0x100000001b3uL
        }
        return h.toString(16).padStart(16, '0')
    }

    private fun nullableQuote(s: String?): String = if (s == null) "null" else quote(s, 200)

    private fun quote(s: String, maxChars: Int): String {
        val sb = StringBuilder("\"")
        val limit = minOf(s.length, maxChars)
        for (i in 0 until limit) {
            when (val c = s[i]) {
                '\\' -> sb.append("\\\\")
                '"' -> sb.append("\\\"")
                '\n' -> sb.append("\\n")
                '\r' -> sb.append("\\r")
                '\t' -> sb.append("\\t")
                else -> if (c.code < 0x20 || c.code == 0x7f) {
                    sb.append("\\u").append(c.code.toString(16).padStart(4, '0'))
                } else {
                    sb.append(c)
                }
            }
        }
        if (s.length > maxChars) sb.append("...")
        sb.append('"')
        return sb.toString()
    }
}
