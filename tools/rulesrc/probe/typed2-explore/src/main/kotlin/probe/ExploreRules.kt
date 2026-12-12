package probe

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.RequiresAnalysisApi
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.analysis.api.KaSession
import org.jetbrains.kotlin.analysis.api.analyze
import org.jetbrains.kotlin.analysis.api.types.KaClassType
import org.jetbrains.kotlin.name.ClassId
import org.jetbrains.kotlin.name.FqName
import org.jetbrains.kotlin.name.Name
import org.jetbrains.kotlin.psi.KtCallableDeclaration
import org.jetbrains.kotlin.psi.KtClassOrObject
import org.jetbrains.kotlin.psi.KtDeclaration
import org.jetbrains.kotlin.psi.KtDeclarationWithReturnType
import org.jetbrains.kotlin.psi.KtDestructuringDeclarationEntry
import org.jetbrains.kotlin.psi.KtLambdaExpression
import org.jetbrains.kotlin.psi.KtNamedDeclaration
import org.jetbrains.kotlin.psi.KtNamedFunction
import org.jetbrains.kotlin.psi.KtParameter
import org.jetbrains.kotlin.psi.KtProperty
import org.jetbrains.kotlin.psi.KtPropertyAccessor

class TypedExploreProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("ProbeTypedExplore")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::ProbeExplore, ::ProbeExploreDeclaration))
}

/**
 * Detekt only, never run by greenlight: every field is read through `runCatching`, because a
 * predicate that throws aborts the whole run (no report, no golden). It records, for every
 * declaration that has a `returnType`, what the Analysis API answers and what it throws.
 * `ERR:<exception class>` marks a throw.
 */
class ProbeExplore(config: Config) : Rule(config, "Explore returnType and the type predicates"),
    RequiresAnalysisApi {

    override fun visitParameter(parameter: KtParameter) {
        super.visitParameter(parameter)
        explore("param", parameter)
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        explore("property", property)
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        explore("function", function)
    }

    override fun visitPropertyAccessor(accessor: KtPropertyAccessor) {
        super.visitPropertyAccessor(accessor)
        explore("accessor", accessor)
    }

    override fun visitDestructuringDeclarationEntry(multiDeclarationEntry: KtDestructuringDeclarationEntry) {
        super.visitDestructuringDeclarationEntry(multiDeclarationEntry)
        explore("destructuring", multiDeclarationEntry)
    }

    override fun visitLambdaExpression(lambdaExpression: KtLambdaExpression) {
        super.visitLambdaExpression(lambdaExpression)
        explore("lambda", lambdaExpression.functionLiteral)
    }

    private fun <T> field(declaration: KtDeclarationWithReturnType, block: KaSession.() -> T): String =
        runCatching { analyze(declaration) { block() }.toString() }
            .getOrElse { "ERR:" + it.javaClass.simpleName }

    private fun explore(kind: String, declaration: KtDeclaration) {
        val d = declaration as KtDeclarationWithReturnType
        val name = declaration.name ?: "<anonymous>"
        val booleanId = ClassId(FqName("kotlin"), Name.identifier("Boolean"))
        val javaBooleanId = ClassId(FqName("java.lang"), Name.identifier("Boolean"))
        val mapEntryId = ClassId(FqName("kotlin.collections"), Name.identifier("Map.Entry"))
        val parts = listOf(
            "owner" to runCatching {
                declaration.parent.javaClass.simpleName + ">" + declaration.parent.parent.javaClass.simpleName
            }.getOrElse { "ERR:" + it.javaClass.simpleName },
            "bool" to field(d) { d.returnType.isBooleanType },
            "string" to field(d) { d.returnType.isStringType },
            "int" to field(d) { d.returnType.isIntType },
            "unit" to field(d) { d.returnType.isUnitType },
            "nullable" to field(d) { d.returnType.isMarkedNullable },
            "kotlinBoolean" to field(d) { d.returnType.isClassType(booleanId) },
            "javaBoolean" to field(d) { d.returnType.isClassType(javaBooleanId) },
            "mapEntry" to field(d) { d.returnType.isClassType(mapEntryId) },
            "topLevel" to field(d) { d.returnType.isClassType(ClassId.topLevel(FqName("kotlin.Boolean"))) },
            "fromString" to field(d) { d.returnType.isClassType(ClassId.fromString("kotlin/Boolean")) },
            "typeKind" to field(d) { d.returnType.javaClass.simpleName },
            "classId" to field(d) { (d.returnType as? KaClassType)?.classId?.asString() },
            "fqName" to field(d) { (d.returnType as? KaClassType)?.classId?.asSingleFqName()?.asString() },
        )
        val named = declaration as? KtNamedDeclaration
        val at = if (named?.nameIdentifier != null) Entity.atName(named) else Entity.from(declaration)
        report(Finding(at, "$kind $name " + parts.joinToString(" ") { "${it.first}=${it.second}" }))
    }
}

/** Issue 167: `returnType` through a `KaSession` helper taking a `KtDeclaration`. */
private fun KaSession.declarationIsInt(declaration: KtDeclaration): Boolean = declaration.returnType.isIntType

/**
 * Detekt only: the `KtDeclaration` overload of `returnType` on a declaration that is not a
 * `KtDeclarationWithReturnType` (a class or object), read through `runCatching`, and on a property
 * for comparison. `ERR:<exception class>` marks a throw.
 */
class ProbeExploreDeclaration(config: Config) : Rule(config, "Explore returnType on a KtDeclaration"),
    RequiresAnalysisApi {

    override fun visitClassOrObject(classOrObject: KtClassOrObject) {
        super.visitClassOrObject(classOrObject)
        explore("class", classOrObject)
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        explore("property", property)
    }

    private fun explore(kind: String, declaration: KtNamedDeclaration) {
        if (declaration.nameIdentifier == null) return
        val int = runCatching { analyze(declaration) { declarationIsInt(declaration) }.toString() }
            .getOrElse { "ERR:" + it.javaClass.simpleName }
        report(Finding(Entity.atName(declaration), "$kind ${declaration.name} declarationInt=$int"))
    }
}
