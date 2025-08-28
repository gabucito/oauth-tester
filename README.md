# OAuth Tester

This is a simple Rust application to test OAuth2 flows with different providers. It is built with Axum and the `oauth2` crate.

## Prerequisites

- Rust: [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)
- Git

## Configuration

To run this application, you need to configure OAuth2 credentials for the providers you want to test.

1.  **Clone the repository:**

    ```bash
    git clone <repository-url>
    cd oauth-tester
    ```

2.  **Create a `.env` file:**

    Create a `.env` file in the root of the project and add the following environment variables:

    ```
    PUBLIC_BASE="http://localhost:3000"
    COOKIE_SECURE="0"

    # Google
    GOOGLE_CLIENT_ID="your-google-client-id"
    GOOGLE_CLIENT_SECRET="your-google-client-secret"

    # GitHub
    GITHUB_CLIENT_ID="your-github-client-id"
    GITHUB_CLIENT_SECRET="your-github-client-secret"
    ```

    - `PUBLIC_BASE`: The public URL of the application. This is used to build the redirect URI.
    - `COOKIE_SECURE`: Set to `1` if you are running the application over HTTPS.

3.  **Obtain OAuth2 credentials:**

    - **Google:**
        1.  Go to the [Google API Console](https://console.developers.google.com/).
        2.  Create a new project.
        3.  Go to **Credentials** and create a new **OAuth client ID**.
        4.  Select **Web application** as the application type.
        5.  Add `http://localhost:3000/auth/callback/google` to the **Authorized redirect URIs**.
        6.  Copy the **Client ID** and **Client Secret** into your `.env` file.

    - **GitHub:**
        1.  Go to your [GitHub Developer settings](https://github.com/settings/developers).
        2.  Create a new **OAuth App**.
        3.  Set the **Homepage URL** to `http://localhost:3000`.
        4.  Set the **Authorization callback URL** to `http://localhost:3000/auth/callback/github`.
        5.  Generate a new client secret.
        6.  Copy the **Client ID** and **Client Secret** into your `.env` file.

## Running the Application

1.  **Build the application:**

    ```bash
    cargo build
    ```

2.  **Run the application:**

    ```bash
    cargo run
    ```

    The application will be running at `http://localhost:3000`.

## Testing

1.  Open your browser and go to `http://localhost:3000/login/google` to test the Google OAuth flow.
2.  Open your browser and go to `http://localhost:3000/login/github` to test the GitHub OAuth flow.

If the authentication is successful, you will see a JSON response with your user information.

## Authentication Workflow

### 1. Login Initiation

1.  **User Action:** You click a login link, which directs your browser to a URL like `/login/google`.
2.  **Backend Receives Request:** The `login` handler in the application receives this request.
3.  **Generate Security Tokens:**
    *   It generates a **PKCE challenge** to prevent authorization code interception attacks.
    *   It creates a unique **CSRF token** (`state`) to protect against cross-site request forgery.
4.  **Store Tokens in Cookie:** The PKCE verifier and the CSRF token are stored together in a secure, short-lived (10-minute) cookie in your browser.
5.  **Construct Authorization URL:** The application builds the unique login URL for the OAuth provider (e.g., Google). This URL includes the application's client ID, the permissions being requested (scopes), the PKCE challenge, and the CSRF token.
6.  **Redirect to Provider:** Your browser is redirected to this provider URL.

### 2. Provider Authentication

7.  **User Login:** You are now on the provider's website (e.g., Google's login page). You enter your credentials and grant the application the requested permissions.
8.  **Redirect Back to App:** After you successfully authenticate, the provider redirects your browser back to the application's "callback" URL, which is `/auth/callback/google`. This redirect includes a temporary `authorization_code` and the original CSRF `state` token as query parameters.

### 3. Token Exchange and User Verification

9.  **Backend Handles Callback:** The `callback` handler in the application receives this request.
10. **Verify CSRF Token:** The application compares the `state` token from the URL with the one it stored in the cookie earlier. If they don't match, the process is aborted for security reasons. The cookie is then deleted.
11. **Exchange Code for Access Token:** The backend makes a secure, direct server-to-server request to the provider. It sends the `authorization_code` it just received, along with the PKCE verifier from the cookie.
12. **Receive Access Token:** The provider validates this information and returns an `access_token`.
13. **Fetch User Information:** Using this `access_token`, the backend makes a final request to the provider's API to get your user profile information (like your name and email).
14. **Login Complete:** At this point, the application has successfully verified your identity. The code currently returns this user information as a JSON object. A complete application would typically proceed to create a session cookie or JWT to keep you logged in and then redirect you to your dashboard.

## Next Steps: From Authentication to Application

Once the user's identity is verified, a real-world application would need to handle user registration, session management, and access control. The `callback` handler currently has a `TODO` section where this logic would be implemented.

Here is a typical workflow for these next steps:

1.  **User Lookup or Registration:**
    *   The application should take the user information (especially the email and the unique provider ID) and check its own database.
    *   **Existing User:** If a user with that provider ID or email already exists, the application confirms their identity.
    *   **New User:** If no matching user is found, the application should create a new user record in the database, storing the provider details.

2.  **Link Multiple Providers (Optional):**
    *   If a user logs in with a new provider (e.g., GitHub) but their email matches an existing account (e.g., one created with Google), the application can link the new provider to the existing user account. This allows the user to log in with either provider.

3.  **Session Management:**
    *   After identifying or registering the user, the application must create a session to keep them logged in for subsequent requests.
    *   This is typically done by generating a **session token** (stored in a secure, HTTP-only cookie) or a **JSON Web Token (JWT)**.
    *   This token is sent back to the user's browser and must be included in future requests to access protected routes.

4.  **Redirect to Application:**
    *   Finally, instead of just returning a JSON response, the backend should redirect the user's browser to a protected area of the application, such as a user dashboard or a welcome page.
