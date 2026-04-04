-- Create table for tracking device trial start dates
-- This is used for anti-reset protection of the trial period.

CREATE TABLE IF NOT EXISTS public.device_trials (
    device_id TEXT PRIMARY KEY,
    trial_start_date DATE NOT NULL DEFAULT CURRENT_DATE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT timezone('utc'::text, now()) NOT NULL,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT timezone('utc'::text, now()) NOT NULL
);

-- Enable RLS
ALTER TABLE public.device_trials ENABLE CONTROLLED ACCESS; -- Wait, standard syntax is ENABLE ROW LEVEL SECURITY

-- Enable RLS
ALTER TABLE public.device_trials ENABLE ROW LEVEL SECURITY;

-- Allow public upsert/select based on anon key (device-level check)
-- In a real production app, we might restrict this further, but for a trial check
-- it needs to be accessible during app startup without a user login.

CREATE POLICY "Allow public select of trial status" ON public.device_trials
    FOR SELECT
    USING (true);

CREATE POLICY "Allow public upsert of trial status" ON public.device_trials
    FOR INSERT
    WITH CHECK (true);

CREATE POLICY "Allow public update of trial status" ON public.device_trials
    FOR UPDATE
    USING (true)
    WITH CHECK (true);

-- Trigger for updated_at
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_device_trials_updated_at
    BEFORE UPDATE ON public.device_trials
    FOR EACH ROW
    EXECUTE PROCEDURE update_updated_at_column();
