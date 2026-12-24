export interface NavLink {
  title: string;
  href: string;
  external?: boolean;
}

/** A titled column of links in the footer. */
export interface FooterGroup {
  title: string;
  links: NavLink[];
}
