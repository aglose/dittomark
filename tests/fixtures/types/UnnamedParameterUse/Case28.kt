package c28

class OnboardingPhoneNumberNavigator(
    private val onNavigateToRequestPin: (String, String) -> Unit,
) {
    fun navigateToRequestPin(
        country: String,
        phoneNumber: String,
    ) {
        onNavigateToRequestPin(country, phoneNumber)
    }
}
