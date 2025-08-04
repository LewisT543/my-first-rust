use std::collections::HashSet;

// This version requires lifetimes ('a) in order to tie the references created to the lifetime of the 'parent' data,
// in this case, the contacts vector.
// fn add_new_contact<'a>(contacts: &'a mut Vec<Contact>, name: &str, email: &str) -> &'a Contact {
//     match contacts.iter().position(|c| c.name == name) {
//         Some(i) => &contacts[i],
//         None => {
//             contacts.push(Contact {
//                 name: name.to_string(),
//                 email: email.to_string(),
//                 phone_numbers: Vec::new(),
//                 tags: HashSet::new()
//             });
//             contacts.last().unwrap()
//         }
//     }
// }

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
enum TagType {
    Work,
    Home,
    Hobbies
}

impl std::fmt::Display for TagType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = match self {
            TagType::Work => "Work",
            TagType::Home => "Home",
            TagType::Hobbies => "Hobbies",
        };
        write!(f, "{}", s)
    }
}

struct Contact {
    name: String,
    email: String,
    phone_numbers: Vec<String>,
    tags: HashSet<TagType>
}

impl Contact {
    fn add_phone_number(&mut self, new_number: &str) -> Result<&Contact, ContactBookError> {
        match self.find_number_index(new_number) {
            Some(_) => Err(ContactBookError::DuplicatePhoneNumber),
            None => {
                self.phone_numbers.push(new_number.to_string());
                Ok(self)
            }
        }
    }

    fn remove_phone_number(&mut self, number: &str) -> Result<&Contact, ContactBookError> {
        match self.find_number_index(number) {
            Some(i) => {
                self.phone_numbers.remove(i);
                Ok(self)
            }
            None => Err(ContactBookError::PhoneNumberNotFound)
        }
    }

    fn add_tag(&mut self, tag: TagType) -> Result<&Contact, ContactBookError> {
        if self.tags.insert(tag) {
            Ok(self)
        } else {
            Err(ContactBookError::DuplicateTag)
        }
    }

    fn remove_tag(&mut self, tag: &TagType) -> Result<&Contact, ContactBookError> {
        if self.tags.remove(tag) {
            Ok(self)
        } else {
            Err(ContactBookError::TagNotFound)
        }
    }

    fn find_number_index(&mut self, number: &str) -> Option<usize> {
        self.phone_numbers.iter().position(|n| n.eq(number))
    }
}

struct ContactBook {
    contacts: Vec<Contact>
}

#[derive(Debug)]
enum ContactBookError {
    ContactNotFound,
    DuplicatePhoneNumber,
    PhoneNumberNotFound,
    DuplicateTag,
    TagNotFound,
    InvalidEmailFormat
}

impl ContactBook {
    fn new() -> Self {
        Self { contacts: Vec::new() }
    }

    fn find_contact_by_name(&self, name: &str) -> Result<&Contact, ContactBookError> {
        match self.find_contact_index(name) {
            Some(i) => Ok(&self.contacts[i]),
            None => Err(ContactBookError::ContactNotFound)
        }
    }

    fn find_contact_by_phone_number(&self, phone_number: &str) -> Result<&Contact, ContactBookError> {
        self.contacts
            .iter()
            .find(|c| c.phone_numbers.iter().any(|n| n == phone_number))
            .ok_or(ContactBookError::ContactNotFound)
    }

    fn find_all_contacts_by_email_domain(&self, email_domain: &str) -> Vec<&Contact> {
        let domain = email_domain.to_lowercase();
        self.contacts
            .iter()
            .filter(|c| {
                c.email
                    .rsplit_once("@")
                    .map(|(_, d)| d.eq_ignore_ascii_case(&domain))
                    .unwrap_or(false)
            })
            .collect()
    }

    fn find_all_by_tags(&self, tag: &TagType) -> Vec<&Contact> {
        self.contacts.iter().filter(|c| c.tags.contains(tag)).collect()
    }

    fn add_new_contact(&mut self, name: &str, email: &str, phone_numbers: Option<Vec<&str>>, tags: Option<HashSet<TagType>>) -> Result<&Contact, ContactBookError> {
        if !is_valid_email(email) {
            return Err(ContactBookError::InvalidEmailFormat)
        }
        match self.find_contact_index(name) {
            Some(i) => Ok(&self.contacts[i]),
            None => {
                self.contacts.push(Contact {
                    name: name.to_string(),
                    email: email.to_string(),
                    phone_numbers: match phone_numbers {
                        None => Vec::new(),
                        Some(numbers) => numbers.iter().map(|n| n.to_string()).collect()
                    },
                    tags: tags.unwrap_or_else(|| HashSet::new())
                });
                self.contacts.last().ok_or(ContactBookError::ContactNotFound)
            }
        }
    }

    fn remove_contact(&mut self, name: &str) -> Result<Contact, ContactBookError> {
        match self.find_contact_index(name) {
            Some(i) => Ok(self.contacts.remove(i)),
            None => Err(ContactBookError::ContactNotFound),
        }
    }

    fn update_contact(&mut self, name: &str, new_email: Option<&str>, new_name: Option<&str>) -> Result<&Contact, ContactBookError> {
        match self.find_contact_mut(name) {
            Some(contact) => {
                if let Some(email) = new_email {
                    contact.email = match is_valid_email(email) {
                        true => email.to_string(),
                        false => Err(ContactBookError::InvalidEmailFormat)?
                    };
                }
                if let Some(new_name) = new_name {
                    contact.name = new_name.to_string();
                }
                Ok(contact)
            },
            None => Err(ContactBookError::ContactNotFound),
        }
    }

    fn add_phone_number(&mut self, name: &str, new_number: &str) -> Result<&Contact, ContactBookError> {
        let contact = self
            .find_contact_mut(name)
            .ok_or(ContactBookError::ContactNotFound)?; // '?' either gives me the OK result or immediately returns the Err from this fn
        contact.add_phone_number(new_number)
    }

    fn remove_phone_number(&mut self, name: &str, number: &str) -> Result<&Contact, ContactBookError> {
        let contact = self
            .find_contact_mut(name)
            .ok_or(ContactBookError::ContactNotFound)?;
        contact.remove_phone_number(number)
    }

    fn add_tag(&mut self, name: &str, tag: TagType) -> Result<&Contact, ContactBookError> {
        let contact = self
            .find_contact_mut(name)
            .ok_or(ContactBookError::ContactNotFound)?;
        contact.add_tag(tag)
    }

    fn remove_tag(&mut self, name: &str, tag: &TagType) -> Result<&Contact, ContactBookError> {
        let contact = self
            .find_contact_mut(name)
            .ok_or(ContactBookError::ContactNotFound)?;
        contact.remove_tag(tag)
    }

    fn find_contact_index(&self, name: &str) -> Option<usize> {
        self.contacts.iter().position(|c| c.name == name)
    }

    fn find_contact_mut(&mut self, name: &str) -> Option<&mut Contact> {
        self.contacts.iter_mut().find(|c| c.name == name)
    }
}

fn is_valid_email(email: &str) -> bool {
    email.contains('@') && email.split('@').nth(1).map_or(false, |d| !d.is_empty())
}
