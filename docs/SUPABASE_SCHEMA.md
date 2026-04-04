# Supabase Schema — Trial Anti-Reset

To enable the cloud-based trial anti-reset protection, you must create the following table in your Supabase project.

```sql
-- device_trials table for tracking trial start dates across multiple devices/reinstalls
CREATE TABLE IF NOT EXISTS public.device_trials (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    device_id TEXT NOT NULL UNIQUE,
    trial_start_date TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    user_email TEXT, -- Optional: link to user if logged in
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- RLS Policies (example: allow authenticated users to read/upsert their own device trials if linked, 
-- or allow all for simple device-based tracking)
ALTER TABLE public.device_trials ENABLE ROW LEVEL SECURITY;

CREATE POLICY "Allow anonymous upsert by device_id" ON public.device_trials
    FOR ALL
    USING (true)
    WITH CHECK (true);
```

> [!IMPORTANT]
> The Rust backend expects this table to exist if the user is signed in to Supabase.
