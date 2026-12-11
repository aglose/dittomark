package c34

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.buildAnnotatedString

@ReadOnlyComposable
@Composable
fun stringResource(id: Int, vararg formatArgs: Any): String = id.toString()

class Price(val formattedValue: String)

class PriceInfo(val reference: Price?, val perUnit: Price?, val showReferencePrice: Boolean)

@Composable
fun Example(price: PriceInfo, savings: String?): AnnotatedString {
    val referencePrice = stringResource(1, price.reference?.formattedValue.orEmpty())
    val perUnit = price.perUnit?.formattedValue?.let { stringResource(2, it) }
    return buildAnnotatedString {
        if (price.showReferencePrice) {
            append(referencePrice)
            append(", ")
        }
        savings?.let {
            append(it)
            append(", ")
        }
        perUnit?.let { append(it) }
    }
}
