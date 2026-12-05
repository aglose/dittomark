package c29

class OnboardingPhoneNumberNavigator(
    private val onNavigateToRequestPin: (country: String, phoneNumber: String) -> Unit,
) {
    fun navigateToRequestPin(
        country: String,
        phoneNumber: String,
    ) {
        onNavigateToRequestPin(country, phoneNumber)
    }
}
