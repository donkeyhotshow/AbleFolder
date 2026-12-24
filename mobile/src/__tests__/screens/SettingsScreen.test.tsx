import React from 'react';
import { render, fireEvent } from '@testing-library/react-native';
import { Linking } from 'react-native';
import { SettingsScreen } from '../../screens/SettingsScreen';

jest.mock('react-native-safe-area-context', () => ({
  useSafeAreaInsets: () => ({ top: 44, bottom: 34, left: 0, right: 0 }),
}));

jest.mock('expo-constants', () => ({
  expoConfig: { version: '1.0.0', sdkVersion: '54.0.0' },
}));

jest.spyOn(Linking, 'openURL').mockImplementation(() => Promise.resolve(true));

describe('SettingsScreen', () => {
  beforeEach(() => jest.clearAllMocks());

  it('explains that data stays on the device without an account', () => {
    const { getByText, queryByText } = render(<SettingsScreen />);
    expect(getByText('On this device')).toBeTruthy();
    expect(getByText('Your projects stay on this device. They are not synced to an account or cloud service.')).toBeTruthy();
    expect(queryByText('Sign Out')).toBeNull();
    expect(queryByText('Delete Account')).toBeNull();
  });

  it('displays app version', () => {
    const { getByText } = render(<SettingsScreen />);
    expect(getByText('1.0.0')).toBeTruthy();
  });

  it('keeps the privacy policy and terms links', () => {
    const { getByLabelText } = render(<SettingsScreen />);
    expect(getByLabelText('Privacy Policy')).toBeTruthy();
    expect(getByLabelText('Terms of Service')).toBeTruthy();
  });

  it('opens the privacy policy', () => {
    const { getByLabelText } = render(<SettingsScreen />);
    fireEvent.press(getByLabelText('Privacy Policy'));
    expect(Linking.openURL).toHaveBeenCalledWith('https://AbleFolder.app/privacy');
  });

  it('keeps accessible support contact', () => {
    const { getByLabelText } = render(<SettingsScreen />);
    fireEvent.press(getByLabelText('Contact Support'));
    expect(Linking.openURL).toHaveBeenCalledWith('mailto:support@AbleFolder.app');
  });
});
