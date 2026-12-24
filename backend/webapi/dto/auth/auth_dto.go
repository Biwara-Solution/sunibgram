package authdto

type RegisterRequest struct {
	Name            string `json:"name"`
	UserName        string `json:"username"`
	Email           string `json:"email"`
	Password        string `json:"password"`
	ConfirmPassword string `json:"confirm_password"`
	Gender          string `json:"gender" validate:"required"`
	BirthdayDate    string `json:"birthday_date"`
	TermsAccepted   bool   `json:"terms_accepted"`
}

type ChangePasswordRequest struct {
	NewPassword     string `json:"new_password"`
	ConfirmPassword string `json:"confirm_password"`
}

type ForgotPasswordRequest struct {
	Email           string `json:"email"`
	Code            string `json:"code"`
	NewPassword     string `json:"new_password"`
	ConfirmPassword string `json:"confirm_password"`
}

type LoginRequest struct {
	Email    string `json:"email"`
	Password string `json:"password"`
}

type LoginResponse struct {
	Message     string `json:"message"`
	AccessToken string `json:"access_token"`
	SID         string `json:"sid"`
	Kept        bool   `json:"kept,omitempty"` // this login stopped the deletion of the account
}

type DeleteAccountRequest struct {
	Password string `json:"password"`
}

type RefreshRequest struct {
	SID string `json:"sid"`
}

type RefreshResponse struct {
	AccessToken string `json:"access_token"`
	SID         string `json:"sid"`
}

type UserData struct {
	UserID   uint   `json:"user_id"`
	Name     string `json:"name"`
	UserName string `json:"username"`
	Email    string `json:"email"`
	RoleID   uint   `json:"role_id"`
}

type ErrorResponse struct {
	Message string `json:"message"`
}

type CloseAccountRequest struct {
	Reason string `json:"reason"`
}
