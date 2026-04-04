# Code Signing Setup

This document describes how to set up code signing for AbleFolder to eliminate Windows SmartScreen warnings and provide better security for users.

## Windows Code Signing

### Requirements

1. **Code Signing Certificate**: Purchase an EV (Extended Validation) or OV (Organization Validation) certificate from a trusted CA:
   - **Recommended providers**: DigiCert, Sectigo, GlobalSign
   - **Cost**: $70-200/year for OV, $300-500/year for EV
   - **EV certificates** provide immediate SmartScreen reputation (recommended)

2. **Hardware Security Module (HSM)** or USB token (for EV certificates)

### Setup Process

#### 1. Certificate Installation

```bash
# Install certificate to Windows Certificate Store
# This is typically done through the certificate provider's tools
```

#### 2. Configure Tauri for Signing

Update `src-tauri/tauri.conf.json`:

```json
{
  "bundle": {
    "windows": {
      "certificateThumbprint": "YOUR_CERTIFICATE_THUMBPRINT",
      "digestAlgorithm": "sha256",
      "timestampUrl": "http://timestamp.digicert.com"
    }
  }
}
```

#### 3. Environment Variables

Set these environment variables in your build environment:

```bash
# Certificate store location (optional, defaults to CurrentUser)
TAURI_SIGNING_PRIVATE_KEY_PATH="path/to/private/key.p12"
TAURI_SIGNING_PRIVATE_KEY_PASSWORD="your_certificate_password"

# Or use certificate thumbprint from Windows store
TAURI_SIGNING_CERTIFICATE_THUMBPRINT="your_certificate_thumbprint"
```

#### 4. GitHub Actions Setup

Add to `.github/workflows/build.yml`:

```yaml
- name: Import Code Signing Certificate
  if: matrix.platform == 'windows-latest'
  run: |
    echo "${{ secrets.WINDOWS_CERTIFICATE }}" | base64 --decode > certificate.p12
    
- name: Build Tauri App (Windows)
  if: matrix.platform == 'windows-latest'
  env:
    TAURI_SIGNING_PRIVATE_KEY_PATH: certificate.p12
    TAURI_SIGNING_PRIVATE_KEY_PASSWORD: ${{ secrets.CERTIFICATE_PASSWORD }}
  run: npm run tauri build
```

### GitHub Secrets Required

Add these secrets to your GitHub repository:

- `WINDOWS_CERTIFICATE`: Base64-encoded .p12 certificate file
- `CERTIFICATE_PASSWORD`: Password for the certificate

## macOS Code Signing

### Requirements

1. **Apple Developer Account** ($99/year)
2. **Developer ID Application Certificate**
3. **Notarization** setup

### Setup Process

#### 1. Certificate Setup

```bash
# Create and download certificates from Apple Developer portal
# Import into Keychain Access
```

#### 2. Configure Tauri

Update `src-tauri/tauri.conf.json`:

```json
{
  "bundle": {
    "macOS": {
      "signingIdentity": "Developer ID Application: Your Name (TEAM_ID)",
      "providerShortName": "YOUR_TEAM_ID",
      "entitlements": "entitlements.plist"
    }
  }
}
```

#### 3. Entitlements File

Create `src-tauri/entitlements.plist`:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>com.apple.security.cs.allow-jit</key>
    <true/>
    <key>com.apple.security.cs.allow-unsigned-executable-memory</key>
    <true/>
    <key>com.apple.security.cs.disable-library-validation</key>
    <true/>
</dict>
</plist>
```

#### 4. Notarization

```bash
# Set up app-specific password for notarization
xcrun notarytool store-credentials "AC_PASSWORD" \
  --apple-id "your-apple-id@example.com" \
  --team-id "YOUR_TEAM_ID" \
  --password "app-specific-password"
```

## Verification

### Windows

```bash
# Verify signature
signtool verify /pa /v "AbleFolder_1.0.0_x64-setup.exe"

# Check certificate details
signtool verify /pa /v /d "AbleFolder_1.0.0_x64-setup.exe"
```

### macOS

```bash
# Verify signature
codesign -v -v "AbleFolder.app"

# Check notarization
spctl -a -v "AbleFolder.app"
```

## Troubleshooting

### Common Issues

1. **Certificate not found**: Ensure certificate is properly installed in the certificate store
2. **Timestamp server errors**: Try alternative timestamp servers:
   - `http://timestamp.digicert.com`
   - `http://timestamp.sectigo.com`
   - `http://timestamp.globalsign.com`

3. **SmartScreen still shows warnings**: 
   - EV certificates provide immediate reputation
   - OV certificates require building reputation over time
   - Ensure certificate is properly chained to a trusted root

### Testing

1. **Test on clean Windows VM** to verify SmartScreen behavior
2. **Use different browsers** to test download warnings
3. **Monitor Windows Defender SmartScreen** reputation over time

## Cost-Benefit Analysis

### Benefits
- ✅ Eliminates SmartScreen warnings
- ✅ Builds user trust
- ✅ Professional appearance
- ✅ Required for some enterprise environments

### Costs
- 💰 Certificate cost: $70-500/year
- ⏱️ Setup time: 4-8 hours initially
- 🔄 Renewal process: Annual
- 🛠️ Build pipeline complexity

### Recommendation

**Start with OV certificate** ($70-200/year) and upgrade to EV if SmartScreen reputation building is too slow. The investment pays off in reduced user friction and increased trust.
