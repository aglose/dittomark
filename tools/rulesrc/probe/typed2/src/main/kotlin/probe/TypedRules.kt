package probe

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.RequiresAnalysisApi
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import dev.detekt.api.config
import dev.detekt.psi.isConstant
import dev.detekt.psi.isOverride
import org.jetbrains.kotlin.analysis.api.KaSession
import org.jetbrains.kotlin.analysis.api.analyze
import org.jetbrains.kotlin.name.ClassId
import org.jetbrains.kotlin.name.FqName
import org.jetbrains.kotlin.name.Name
import org.jetbrains.kotlin.psi.KtCallableDeclaration
import org.jetbrains.kotlin.psi.KtDeclaration
import org.jetbrains.kotlin.psi.KtDeclarationWithReturnType
import org.jetbrains.kotlin.psi.KtNamedFunction
import org.jetbrains.kotlin.psi.KtParameter
import org.jetbrains.kotlin.psi.KtProperty

class TypedProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("ProbeTyped")

    override fun instance(): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            ::ProbeReturnType,
            ::ProbeNotBoolean,
            ::ProbeNullable,
            ::ProbeClassIdForms,
            ::ProbeBooleanNaming,
            ::ProbeDeclarationHelper,
            ::ProbeDeclarationHelperExpr,
        ),
    )
}

/**
 * Greenlight runs these too, so none of them uses `try` or `runCatching`: every input of
 * `typed-src/` was shown by the explorer (`typed2-explore`) never to throw.
 */

/** What each of the five type predicates and `isClassType` answers for every named declaration. */
class ProbeReturnType(config: Config) : Rule(config, "Probe returnType and the type predicates"),
    RequiresAnalysisApi {

    override fun visitParameter(parameter: KtParameter) {
        super.visitParameter(parameter)
        describe("param", parameter)
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        describe("property", property)
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        describe("function", function)
    }

    private fun describe(kind: String, declaration: KtCallableDeclaration) {
        val name = declaration.name ?: return
        val booleanId = ClassId(FqName("kotlin"), Name.identifier("Boolean"))
        val javaBooleanId = ClassId(FqName("java.lang"), Name.identifier("Boolean"))
        val d = declaration as KtDeclarationWithReturnType
        val message = analyze(declaration) {
            val type = d.returnType
            "$kind $name bool=${type.isBooleanType} string=${type.isStringType} int=${type.isIntType} " +
                "unit=${type.isUnitType} nullable=${type.isMarkedNullable} " +
                "kotlinBoolean=${type.isClassType(booleanId)} javaBoolean=${type.isClassType(javaBooleanId)}"
        }
        report(Finding(Entity.atName(declaration), message))
    }
}

/** The negated direction: reports a declaration whose type is not kotlin.Boolean. */
class ProbeNotBoolean(config: Config) : Rule(config, "Probe a negated type predicate"),
    RequiresAnalysisApi {

    override fun visitParameter(parameter: KtParameter) {
        super.visitParameter(parameter)
        check(parameter)
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        check(property)
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        check(function)
    }

    private fun check(declaration: KtCallableDeclaration) {
        val name = declaration.name ?: return
        val notBoolean = analyze(declaration) { !(declaration as KtDeclarationWithReturnType).returnType.isBooleanType }
        if (notBoolean) report(Finding(Entity.atName(declaration), "not Boolean: $name"))
    }
}

/** `isMarkedNullable` on its own. */
class ProbeNullable(config: Config) : Rule(config, "Probe isMarkedNullable"),
    RequiresAnalysisApi {

    override fun visitParameter(parameter: KtParameter) {
        super.visitParameter(parameter)
        check(parameter)
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        check(property)
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        check(function)
    }

    private fun check(declaration: KtCallableDeclaration) {
        val name = declaration.name ?: return
        val nullable = analyze(declaration) { (declaration as KtDeclarationWithReturnType).returnType.isMarkedNullable }
        if (nullable) report(Finding(Entity.atName(declaration), "nullable: $name"))
    }
}

/** The other ways to build a `ClassId`, and a nested class name written with a dot. */
class ProbeClassIdForms(config: Config) : Rule(config, "Probe ClassId constructors"),
    RequiresAnalysisApi {

    override fun visitParameter(parameter: KtParameter) {
        super.visitParameter(parameter)
        describe(parameter)
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        describe(property)
    }

    private fun describe(declaration: KtCallableDeclaration) {
        val name = declaration.name ?: return
        val d = declaration as KtDeclarationWithReturnType
        val mapEntry = ClassId(FqName("kotlin.collections"), Name.identifier("Map.Entry"))
        val message = analyze(declaration) {
            val type = d.returnType
            "$name mapEntry=${type.isClassType(mapEntry)} " +
                "topLevel=${type.isClassType(ClassId.topLevel(FqName("kotlin.Boolean")))} " +
                "fromString=${type.isClassType(ClassId.fromString("kotlin/Boolean"))} " +
                "fromStringJava=${type.isClassType(ClassId.fromString("java/lang/Boolean"))} " +
                "equal=${ClassId.topLevel(FqName("kotlin.Boolean")) == ClassId(FqName("kotlin"), Name.identifier("Boolean"))}"
        }
        report(Finding(Entity.atName(declaration), message))
    }
}

/**
 * detekt's own `BooleanPropertyNaming` as alpha.5 ships it (re-typed from its bytecode), the likely
 * template of the adopter's rules.
 */
class ProbeBooleanNaming(config: Config) : Rule(config, "Boolean property naming"),
    RequiresAnalysisApi {

    private val allowedPattern: Regex by config("^(is|has|are)", String::toRegex)

    override fun visitParameter(parameter: KtParameter) {
        super.visitParameter(parameter)
        if (parameter.hasValOrVar()) {
            validateDeclaration(parameter)
        }
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        validateDeclaration(property)
    }

    private fun validateDeclaration(declaration: KtCallableDeclaration) {
        val name = declaration.name ?: return
        if ((isKotlinBooleanType(declaration) || isJavaBooleanType(declaration)) &&
            !declaration.isConstant() &&
            !allowedPattern.containsMatchIn(name) &&
            !declaration.isOverride()
        ) {
            report(
                Finding(
                    Entity.atName(declaration),
                    "Boolean property name should match a $allowedPattern pattern. Actual name is $name",
                ),
            )
        }
    }

    private fun isKotlinBooleanType(declaration: KtCallableDeclaration): Boolean =
        analyze(declaration) { (declaration as KtDeclarationWithReturnType).returnType.isBooleanType }

    private fun isJavaBooleanType(declaration: KtCallableDeclaration): Boolean =
        analyze(declaration) {
            (declaration as KtDeclarationWithReturnType).returnType
                .isClassType(ClassId(FqName("java.lang"), Name.identifier("Boolean")))
        }
}

/**
 * Issue 167: `returnType` read through a `KaSession` helper whose parameter is a `KtDeclaration`
 * (the deprecated overload, which casts to `KtDeclarationWithReturnType`), with a block body.
 * Every declaration visited here is a `KtDeclarationWithReturnType`, so the cast never throws;
 * the explorer (`ProbeExploreDeclaration`) records the throw on one that is not.
 */
private fun KaSession.isIntDeclaration(declaration: KtDeclaration): Boolean {
    val type = declaration.returnType
    return type.isIntType
}

/** The same with an expression body. */
private fun KaSession.isIntDeclarationExpr(declaration: KtDeclaration): Boolean = declaration.returnType.isIntType

/** Reports each Int parameter, property and named function through the block-body helper. */
class ProbeDeclarationHelper(config: Config) : Rule(config, "Probe returnType through a KtDeclaration helper"),
    RequiresAnalysisApi {

    override fun visitParameter(parameter: KtParameter) {
        super.visitParameter(parameter)
        check("param", parameter)
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        check("property", property)
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        check("function", function)
    }

    private fun check(kind: String, declaration: KtCallableDeclaration) {
        val name = declaration.name ?: return
        if (analyze(declaration) { isIntDeclaration(declaration) }) {
            report(Finding(Entity.atName(declaration), "$kind integer via helper: $name"))
        }
    }
}

/** The expression-body helper, and its negation: every declaration whose type is not Int. */
class ProbeDeclarationHelperExpr(config: Config) : Rule(config, "Probe returnType through a KtDeclaration helper, expression body"),
    RequiresAnalysisApi {

    override fun visitParameter(parameter: KtParameter) {
        super.visitParameter(parameter)
        check("param", parameter)
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        check("property", property)
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        check("function", function)
    }

    private fun check(kind: String, declaration: KtCallableDeclaration) {
        val name = declaration.name ?: return
        val int = analyze(declaration) { isIntDeclarationExpr(declaration) }
        report(Finding(Entity.atName(declaration), if (int) "$kind integer (expression helper): $name" else "$kind not integer (expression helper): $name"))
    }
}
