declare global {
  namespace App {
    interface PageState {
      /** A photo covers the screen. Back closes it. */
      viewer?: boolean;
    }
  }
  interface Window {
    /** Asked by the script in app.html, before the other code was here. Empty when that failed. */
    earlySession?: Promise<Response | undefined>;
  }
}

export {};
