import Container from "./ui/Container";
import AbleFolderLogo from "./AbleFolderLogo";

export default function Footer() {
  return (
    <footer className="border-t border-border py-12">
      <Container>
        <div className="flex flex-col items-center gap-6 sm:flex-row sm:justify-between">
          <AbleFolderLogo variant="full" height={32} tagline />
        </div>

        <div className="mt-8 flex flex-col items-center gap-2 text-sm text-muted sm:flex-row sm:justify-between">
          <div className="flex flex-wrap justify-center gap-4">
            <a href="/privacy" className="transition-colors hover:text-body">
              Privacy Policy
            </a>
            <a href="/terms" className="transition-colors hover:text-body">
              Terms of Service
            </a>
            <a href="/refund" className="transition-colors hover:text-body">
              Refund Policy
            </a>
            <a
              href="mailto:support@AbleFolder.app"
              className="transition-colors hover:text-body"
            >
              support@AbleFolder.app
            </a>
          </div>
          <p>&copy; {new Date().getFullYear()} AbleFolder. Made by a producer, for producers.</p>
        </div>
      </Container>
    </footer>
  );
}

