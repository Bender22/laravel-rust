use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    #[auth(username)]
    pub username: String,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub role: String,
    #[default]
    pub is_admin: bool,
    #[default]
    pub must_change_password: bool,
    #[default]
    pub token_version: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_administrator(&self) -> bool {
        self.is_admin || self.role == "admin"
    }

    pub fn capitalize_initial(value: &str) -> String {
        let mut characters = value.trim().chars();
        let Some(first) = characters.next() else {
            return String::new();
        };

        let mut capitalized = first.to_uppercase().collect::<String>();
        capitalized.extend(characters);
        capitalized
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        let email = fake.unique().email();
        let name = fake.name();

        create!(User {
            username: email.clone(),
            name: User::capitalize_initial(&name),
            email,
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
