use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{SalarySetting, User, WorkDay};

#[derive(Serialize)]
struct SalarySettingsView {
    hourly_rate_cents: i64,
    overtime_rate_cents: i64,
    holiday_rate_cents: i64,
    holiday_overtime_rate_cents: i64,
    regular_daily_minutes: i32,
    autonomous_community: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSalarySettings {
    #[validate(min_value(0), max_value(100000000))]
    hourly_rate_cents: i64,
    #[validate(min_value(0), max_value(100000000))]
    overtime_rate_cents: i64,
    #[validate(min_value(0), max_value(100000000))]
    holiday_rate_cents: i64,
    #[validate(min_value(0), max_value(100000000))]
    holiday_overtime_rate_cents: i64,
    #[validate(min_value(1), max_value(1440))]
    regular_daily_minutes: i32,
    autonomous_community: String,
}

fn is_valid_autonomous_community(code: &str) -> bool {
    code.is_empty()
        || matches!(
            code,
            "ES-AN"
                | "ES-AR"
                | "ES-AS"
                | "ES-IB"
                | "ES-CN"
                | "ES-CB"
                | "ES-CM"
                | "ES-CL"
                | "ES-CT"
                | "ES-VC"
                | "ES-EX"
                | "ES-GA"
                | "ES-RI"
                | "ES-MD"
                | "ES-MC"
                | "ES-NC"
                | "ES-PV"
                | "ES-CE"
                | "ES-ML"
        )
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreWorkDay {
    work_date: laravel::time::civil::Date,
    entry_mode: String,
    worked_minutes: Option<i32>,
    #[validate(min_value(0), max_value(1439))]
    started_at_minute: Option<i32>,
    #[validate(min_value(0), max_value(1439))]
    ended_at_minute: Option<i32>,
    is_holiday: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateWorkDay {
    work_date: laravel::time::civil::Date,
    entry_mode: String,
    worked_minutes: Option<i32>,
    #[validate(min_value(0), max_value(1439))]
    started_at_minute: Option<i32>,
    #[validate(min_value(0), max_value(1439))]
    ended_at_minute: Option<i32>,
    is_holiday: bool,
}

fn resolve_work_duration(
    entry_mode: &str,
    worked_minutes: Option<i32>,
    started_at_minute: Option<i32>,
    ended_at_minute: Option<i32>,
) -> laravel::Result<(i32, Option<i32>, Option<i32>)> {
    match entry_mode {
        "hours" => {
            let Some(minutes) = worked_minutes.filter(|minutes| (1..=1440).contains(minutes)) else {
                invalid!(worked_minutes => "Indica una duración entre 1 minuto y 24 horas.");
            };
            Ok((minutes, None, None))
        }
        "times" => {
            let (Some(start), Some(end)) = (started_at_minute, ended_at_minute) else {
                invalid!(started_at_minute => "Indica la hora de entrada y la de salida.");
            };
            if !(0..1440).contains(&start) || !(0..1440).contains(&end) || start == end {
                invalid!(ended_at_minute => "La salida debe ser distinta de la entrada.");
            }

            let minutes = if end > start { end - start } else { 1440 - start + end };
            Ok((minutes, Some(start), Some(end)))
        }
        _ => invalid!(entry_mode => "Selecciona una forma válida de registrar la jornada."),
    }
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let settings = SalarySetting::first_where(SalarySetting::user_id.eq(user.id))
        .await?
        .map_or(
            SalarySettingsView {
                hourly_rate_cents: 0,
                overtime_rate_cents: 0,
                holiday_rate_cents: 0,
                holiday_overtime_rate_cents: 0,
                regular_daily_minutes: 480,
                autonomous_community: String::new(),
            },
            |settings| SalarySettingsView {
                hourly_rate_cents: settings.hourly_rate_cents,
                overtime_rate_cents: settings.overtime_rate_cents,
                holiday_rate_cents: settings.holiday_rate_cents,
                holiday_overtime_rate_cents: settings.holiday_overtime_rate_cents,
                regular_daily_minutes: settings.regular_daily_minutes,
                autonomous_community: settings.autonomous_community,
            },
        );
    let work_days = WorkDay::query()
        .filter(WorkDay::user_id.eq(user.id))
        .order_by(WorkDay::work_date.desc())
        .get()
        .await?;
    let today = laravel::now().format("%Y-%m-%d").to_string();

    Ok(inertia::render(
        "SalaryPlanner/Index",
        props! { user, settings, work_days, today },
    ))
}

pub async fn update_settings(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateSalarySettings>,
) -> laravel::Result<Redirect> {
    if !is_valid_autonomous_community(&form.autonomous_community) {
        invalid!(autonomous_community => "Selecciona una comunidad autónoma válida.");
    }

    if let Some(mut settings) = SalarySetting::first_where(SalarySetting::user_id.eq(user.id)).await? {
        update!(settings {
            hourly_rate_cents: form.hourly_rate_cents,
            overtime_rate_cents: form.overtime_rate_cents,
            holiday_rate_cents: form.holiday_rate_cents,
            holiday_overtime_rate_cents: form.holiday_overtime_rate_cents,
            regular_daily_minutes: form.regular_daily_minutes,
            autonomous_community: form.autonomous_community,
        })
        .await?;
    } else {
        create!(SalarySetting {
            user_id: user.id,
            hourly_rate_cents: form.hourly_rate_cents,
            overtime_rate_cents: form.overtime_rate_cents,
            holiday_rate_cents: form.holiday_rate_cents,
            holiday_overtime_rate_cents: form.holiday_overtime_rate_cents,
            regular_daily_minutes: form.regular_daily_minutes,
            autonomous_community: form.autonomous_community,
        })
        .await?;
    }

    Ok(Redirect::to("/salary-planner"))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreWorkDay>,
) -> laravel::Result<Redirect> {
    let (worked_minutes, started_at_minute, ended_at_minute) = resolve_work_duration(
        &form.entry_mode,
        form.worked_minutes,
        form.started_at_minute,
        form.ended_at_minute,
    )?;

    create!(WorkDay {
        user_id: user.id,
        work_date: form.work_date,
        worked_minutes,
        started_at_minute,
        ended_at_minute,
        is_holiday: form.is_holiday,
    })
    .await?;

    Ok(Redirect::to("/salary-planner"))
}

pub async fn update_day(
    Authenticated(user): Authenticated<User>,
    mut work_day: WorkDay,
    Valid(form): Valid<UpdateWorkDay>,
) -> laravel::Result<Redirect> {
    if work_day.user_id != user.id {
        return Err(laravel::abort(403));
    }

    let (worked_minutes, started_at_minute, ended_at_minute) = resolve_work_duration(
        &form.entry_mode,
        form.worked_minutes,
        form.started_at_minute,
        form.ended_at_minute,
    )?;

    update!(work_day {
        work_date: form.work_date,
        worked_minutes,
        started_at_minute,
        ended_at_minute,
        is_holiday: form.is_holiday,
    })
    .await?;

    Ok(Redirect::to("/salary-planner"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, work_day: WorkDay) -> laravel::Result<Redirect> {
    if work_day.user_id != user.id {
        return Err(laravel::abort(403));
    }

    work_day.delete().await?;
    Ok(Redirect::to("/salary-planner"))
}
